#!/usr/bin/env bash
# scripts/preflight.sh — local reproduction of the CI gates before `git push`.
# Every command is the one CI runs. A step this file does not cover is a step
# that can only fail remotely — when a workflow changes, regenerate this file
# in the same commit (checks no workflow runs go in scripts/preflight.local.sh).
# Run `--quick` before every push.
#
# usage: scripts/preflight.sh [--quick]   (--quick skips the test / bench suites)
# generator rev eac8a868aa22d7410344c5257e4b03ab4565e422
# local steps: scripts/preflight.local.sh 79042f8839f498f5d2d014c1d9028771f7f514b6
set -euo pipefail
[ -z "${ALICE_PREFLIGHT_RUNNING:-}" ] || { echo "preflight: already running in this process tree (pid ${ALICE_PREFLIGHT_RUNNING}): a step runs this file again" >&2; exit 1; }
export ALICE_PREFLIGHT_RUNNING=$$
cd "$(dirname "$0")/.."
# --- heavy slot (begin) ---
# ALICE_HEAVY_SLOTS (default 2, 1..16) heavy runs at a time on this machine. Slot k is a lock the kernel holds (flock
# on $ALICE_HEAVY_SLOT_DIR/lock.<k>, default $HOME/.cache/alice-heavy-slot) for as long as its holder lives. A small
# keeper process (perl) takes it and exits within a second of the holder's death, so a killed holder frees the slot
# and no child of the holder keeps it. Waiters queue: each keeper leaves a ticket in queue/ named
# `<start time %017.6f>-<pid>` for a `work` take and `0<start time>-<pid>` for a `land` take (a work ticket older
# than ALICE_HEAVY_SLOT_AGE_SECS, default 9000, renames itself to the land form), and only the first live ticket in
# the names' sort order may take a free slot: land before work, then by arrival. Copies of this block from before
# the classes write work tickets and use the same sort, so old and new waiters agree on the order. A ticket whose
# keeper is gone (a crash) is skipped and removed. A priority file ($ALICE_HEAVY_SLOT_DIR/priority: one label per
# line, top first; `#` starts a comment) ranks the waiters whose label is a line or starts with "<line>-" before all
# others: their tickets are named `00<rank, 2 digits><0 land | 1 work><start time>-<pid>`, so they sort first for
# every copy of this block, an older one too (it sorts the names). A waiter re-reads the file each poll and renames
# its ticket when its rank changes; an unlisted label keeps the names above; a line that is not a label is ignored
# with a warning; a rank never takes a held slot. The light slot (heavy_slot_acquire <label> <tool> <class> light)
# is the same with light.0, queue-light/, info-light.0 and a `light-keeper` title. A waiter prints its place and its wait once a minute. The keeper of slot k names
# itself `alice-heavy-slot keeper slot=<k> holder=<pid> dirhex=<the dir's bytes in hex> end` (its process title,
# which no file cleanup removes; the dir in hex so no dir can end the title early), and the holder of slot k is read
# from there (only from a perl process, and only while the holder lives); `info.<k>` only adds the holder's label and tool, and a
# release removes it only while it names the releasing shell. A wait whose place has not moved for ALICE_HEAVY_SLOT_STALL_SECS (default 10800) or past ALICE_HEAVY_SLOT_TIMEOUT in all (default 28800) fails; the holder's own nested runs
# (ALICE_HEAVY_SLOT_HELD) run inside its slot.
heavy_slot_dir() { printf '%s\n' "${ALICE_HEAVY_SLOT_DIR:-$HOME/.cache/alice-heavy-slot}"; }
# Disk admission (disk_reserve.py) is on for every heavy and short take; no environment name turns it off. A test
# turns it off for its own slot dir only, with a file `disk-admission-off` in that dir. A slot dir under the account's
# home (from the password database, whatever HOME says) refuses the file: the machine's queue (.cache/alice-heavy-slot
# there) and the Air's receipt queue (remote-receipts/slot there) always admit by disk; a test's dir is a temporary dir.
# Prints nothing but a refusal; returns 0 = admission on, 1 = off (a test's dir), 2 = refused.
heavy_slot_disk_admits() {
  local d="$1" home
  [ -e "$d/disk-admission-off" ] || return 0
  home=$(perl -e 'print((getpwuid($<))[7])')
  local real
  real=$(cd "$d" 2>/dev/null && pwd -P) || real=$d
  home=$(cd "$home" 2>/dev/null && pwd -P) || home=""
  case "$real/" in
    "$home"/*)
      echo "heavy slot: $d/disk-admission-off is refused in a slot dir under the account's home (remove it; disk admission stays on)" >&2
      return 2 ;;
  esac
  [ -n "$home" ] || { echo "heavy slot: the account's home is unknown; $d/disk-admission-off is refused" >&2; return 2; }
  return 1
}
heavy_slot_count() {
  case "${ALICE_HEAVY_SLOTS:-2}" in
    [1-9] | 1[0-6]) printf '%s\n' "${ALICE_HEAVY_SLOTS:-2}" ;;
    *) echo "heavy slot: ALICE_HEAVY_SLOTS must be an integer from 1 to 16 (got '${ALICE_HEAVY_SLOTS:-}')" >&2; return 1 ;;
  esac
}
# whether $1 is a perl process (a keeper): its title is its own, so the executable is checked (macOS keeps it as
# the accounting name `ucomm`; Linux sets comm from the title, so the executable's path is read there)
heavy_slot_is_perl() {
  local exe
  if [ -e "/proc/$1/exe" ]; then
    exe=$(readlink "/proc/$1/exe" 2>/dev/null) || return 1
    case "${exe##*/}" in perl*) return 0 ;; *) return 1 ;; esac
  fi
  [ "$(ps -o ucomm= -p "$1" 2>/dev/null | tr -d ' ')" = perl ]
}
# "<k> <holder pid>" of every slot of $1 held by a live keeper (from the keepers' process titles: a perl process
# whose title names this dir, while its holder lives). A slot whose keeper has no title (a keeper of a copy of this
# block from before the titles: an older generated preflight, or a run started before the update) is read from
# info.<k> while its holder lives and lock.<k> is held
heavy_slot_live() {
  local d=$1 hex titled="" f k h p
  hex=$(printf '%s' "$d" | od -An -tx1 | tr -d ' \n')
  while read -r p k h; do
    heavy_slot_is_perl "$p" || continue
    kill -0 "$h" 2>/dev/null || continue
    titled="${titled:+$titled
}$k $h"
  done < <(ps -A -ww -o pid=,command= 2>/dev/null | awk -v hex="$hex" '
    { if (match($0, /alice-heavy-slot keeper slot=[0-9]+ holder=[0-9]+ dirhex=[0-9a-f]+ end/)) {
        split(substr($0, RSTART, RLENGTH), w, /[ =]/)
        if (w[8] == hex) print $1, w[4], w[6] } }')
  {
    [ -n "$titled" ] && printf '%s\n' "$titled"
    for f in "$d"/info.*; do
      k=${f##*/info.}
      case "$k" in '' | *[!0-9]*) continue ;; esac
      printf '%s\n' "$titled" | awk -v k="$k" '$1 == k { found = 1 } END { exit !found }' && continue
      h=$(sed -n 1p "$f" 2>/dev/null)
      case "$h" in '' | *[!0-9]*) continue ;; esac
      kill -0 "$h" 2>/dev/null || continue
      perl -MFcntl=:flock -e 'open(my $f, ">>", $ARGV[0]) or exit 1; exit(flock($f, LOCK_EX | LOCK_NB) ? 1 : 0)' \
        "$d/lock.$k" 2>/dev/null || continue
      printf '%s %s\n' "$k" "$h"
    done
  } | sort -n
}
# "label pid (tool)" of every held slot, joined with ", " (the label and tool from info.<k> while it names the
# holder, `unlabelled` otherwise)
heavy_slot_holders() {
  local d=$1 k h f out=""
  while read -r k h; do
    f="$d/info.$k"
    if [ "$(sed -n 1p "$d/info.short.0" 2>/dev/null)" = "$h" ]; then f="$d/info.short.0"; fi
    if [ "$(sed -n 1p "$f" 2>/dev/null)" = "$h" ]; then
      out="${out:+$out, }$(sed -n 3p "$f") pid $h ($(sed -n 4p "$f"))"
    else
      out="${out:+$out, }unlabelled pid $h (info.$k missing)"
    fi
  done < <(heavy_slot_live "$d")
  printf '%s\n' "${out:-nobody}"
}
heavy_slot_acquire() {
  local label=$1 tool=$2 class=${3:-${ALICE_HEAVY_SLOT_CLASS:-work}} pool=${4:-heavy} d n k f line err \
    limit="${ALICE_HEAVY_SLOT_TIMEOUT:-}" stall="${ALICE_HEAVY_SLOT_STALL_SECS:-10800}" age="${ALICE_HEAVY_SLOT_AGE_SECS:-9000}" queue=queue lock=lock. \
    info=info. title=keeper
  case "$class" in land | work) ;; *) echo "heavy slot: the class must be land or work (got '$class')" >&2; return 2 ;; esac
  # a waiter gives up when its place has not moved up for ALICE_HEAVY_SLOT_STALL_SECS (default 3 h: no holder finished
  # in that time), or past ALICE_HEAVY_SLOT_TIMEOUT in all (default 8 h, far above the longest wait seen, 2.7 h on
  # 2026-11-07); a run still moving up is never dropped for its total wait alone before that (a 2 h total limit dropped
  # three that day). HEAVY_SLOT_WAIT_END says which (stalled / timeout) for the take record
  if [ -z "$limit" ]; then limit=28800; fi
  case "$stall" in '' | *[!0-9]*) echo "heavy slot: ALICE_HEAVY_SLOT_STALL_SECS must be a whole number of seconds" >&2; return 2 ;; esac
  HEAVY_SLOT_WAIT_END=""
  # HEAVY_SLOT_RESERVE_KEY (the caller's: repository, commit, label): a waiter restarted within
  # ALICE_HEAVY_SLOT_RESERVE_SECS (default 1800) of its predecessor's death gets that place back
  local rkey="" hold="${ALICE_HEAVY_SLOT_RESERVE_SECS:-1800}"
  case "$hold" in '' | *[!0-9]*) echo "heavy slot: ALICE_HEAVY_SLOT_RESERVE_SECS must be a whole number of seconds" >&2; return 2 ;; esac
  if [ -n "${HEAVY_SLOT_RESERVE_KEY:-}" ]; then
    rkey=$(printf '%s|%s|%s' "$HEAVY_SLOT_RESERVE_KEY" "$pool" "$class" | shasum -a 256 2>/dev/null | cut -c1-40)
  fi
  case "$age" in '' | *[!0-9]*) echo "heavy slot: ALICE_HEAVY_SLOT_AGE_SECS must be a whole number of seconds" >&2; return 2 ;; esac
  d=$(heavy_slot_dir)
  n=$(heavy_slot_count) || return 1
  if [ -n "${ALICE_HEAVY_SLOT_HELD:-}" ] && kill -0 "$ALICE_HEAVY_SLOT_HELD" 2>/dev/null; then
    heavy_slot_live "$d" | awk -v h="$ALICE_HEAVY_SLOT_HELD" '$2 == h { found = 1 } END { exit !found }' && return 0
  fi
  if [ "$pool" = light ]; then
    # one light slot; a light take inside a light holder runs inside it
    if [ -n "${ALICE_HEAVY_SLOT_LIGHT_HELD:-}" ] && kill -0 "$ALICE_HEAVY_SLOT_LIGHT_HELD" 2>/dev/null; then return 0; fi
    n=1 queue=queue-light lock=light. info=info-light. title=light-keeper
  elif [ "$pool" = short ]; then
    # one short slot, its own queue; a nested take (the preflight inside) adopts it through ALICE_HEAVY_SLOT_HELD above
    n=1 queue=queue-short lock=short. info=info.short.
  fi
  # disk reservations (disk_reserve.py): heavy and short takes, unless a test's slot dir turns them off
  local dscript="" dkey="${HEAVY_SLOT_DISK_KEY:-$label}" dadm=0
  if [ "$pool" != light ]; then
    heavy_slot_disk_admits "$d" || dadm=$?
    [ "$dadm" = 2 ] && return 2
  fi
  if [ "$pool" != light ] && [ "$dadm" = 0 ]; then
    dscript="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/disk_reserve.py"
    [ -f "$dscript" ] || dscript=""
  fi
  if ! err=$(mkdir -p "$d/$queue" 2>&1); then
    echo "heavy slot: cannot create $d: ${err:-not writable}" >&2
    return 1
  fi
  for k in $(seq 0 $((n - 1))); do
    if ! err=$({ : >> "$d/$lock$k"; } 2>&1); then
      echo "heavy slot: cannot create $d: ${err:-not writable}" >&2
      return 1
    fi
  done
  # (the keeper closes fd 7, the GPU lane's lock, before it starts: `<(exec 7>&-; exec …)`, since bash 3.2 leaves the
  # descriptor open for `<(exec perl … 7>&-)`, measured 2026-11-25)
  exec 8< <(exec 7>&-; exec perl -MFcntl=:flock -MTime::HiRes=time,sleep -e '
    my ($dir, $n, $limit, $stall, $class, $age, $qname, $lock, $title, $label, $rkey, $hold, $dscript, $dkey, $pool, $infop) = @ARGV;
    my $orig = $class;  # (a promoted work waiter ranks as land but is still a work take for the one-work rule)
    # disk (disk_reserve.py admit): the head of the queue takes a slot only when the disk can hold its build next to
    # what the running takes will still grow; asked at most every 5 s while first (it reads df and the small files
    # of the trackers, no du), so a take that ends frees its reservation for the next one within seconds
    my ($dok, $dlast, $dwhy) = (1, 0, "");
    my $parent = getppid(); $| = 1;
    my $q = "$dir/$qname";
    my $stamp = sprintf("%017.6f", time);
    # a waiter that died keeps its place for $hold s: a new waiter of the same key (repository, commit, label; the
    # caller hashes it) whose previous waiter is gone takes the old arrival time, so it sorts where it stood
    my $rdir = "$dir/reserve-$qname"; my $res = ""; my $touched = 0;
    if (defined $rkey && $rkey =~ /^[0-9a-f]{40}$/) {
      mkdir $rdir;
      if (opendir(my $rd, $rdir)) {
        for my $f (grep { /^[0-9a-f]{40}$/ } readdir $rd) { my $m = (stat("$rdir/$f"))[9]; unlink "$rdir/$f" if defined $m && time - $m > $hold + 60 }
        closedir $rd;
      }
      $res = "$rdir/$rkey";
      if (open(my $rf, "<", $res)) {
        my ($s, $p) = split " ", (scalar(<$rf>) // ""); close $rf;
        my $m = (stat($res))[9];
        if (defined $s && $s =~ /^\d+\.\d+$/ && $p && $p =~ /^\d+$/ && !kill(0, $p) && defined $m && time - $m <= $hold) { $stamp = $s }
      }
      if (open(my $wf, ">", "$res.tmp")) { print $wf "$stamp $$\n"; close $wf; rename "$res.tmp", $res }
      $touched = time;
    }
    my %warned;
    my $name = sub {
      my $r;
      if (defined $label && open(my $pf, "<", "$dir/priority")) {
        my ($i, $ln) = (0, 0);
        while (my $line = <$pf>) {
          $ln++; chomp $line; (my $l = $line) =~ s/#.*//; $l =~ s/^\s+|\s+$//g;
          next if $l eq "";
          if ($l !~ /^[A-Za-z0-9._-]+$/) {
            print STDERR "heavy slot: priority file line $ln ignored (not a label): $line\n" unless $warned{$ln}++;
            next;
          }
          if ($label eq $l || index($label, "$l-") == 0) { $r = $i; last }
          last if ++$i > 99;
        }
        close $pf;
      }
      my $landish = $class =~ /^land/;
      return defined $r ? sprintf("00%02d%s%s-%d", $r, $landish ? "0" : "1", $stamp, $$) : ($landish ? "0" : "") . "$stamp-$$";
    };
    my $me = $name->();
    my $ticket = "$q/$me";
    open(my $tf, ">", $ticket) or do { print "error $!\n"; exit 2 }; print $tf ($label // ""), "\n"; close $tf;
    # the commit this take is for, beside the ticket: `.meta-<pid>` (JSON: label, pid, start, top = the checkout, sha;
    # `end` written when the keeper exits). scripts/land_reserve.py reads it: a waiting or running take keeps the
    # landing reservation of its holder alive (2026-11-24: a reservation sized for a 2 h CI expired while its local receipt
    # waited 10 h here). A dotfile keyed by pid and never renamed, so the ticket sort and the status readers (which
    # read digit-led names) skip it; a take outside a git checkout writes none; a meta older than a day goes
    my $metaf = "$q/.meta-$$";
    my $metaj = "";
    {
      my $js = sub { my $v = shift; $v =~ s/([\\"])/\\$1/g; $v =~ s/[\x00-\x1f]//g; "\"$v\"" };
      my @g = `git rev-parse --show-toplevel HEAD 2>/dev/null`; chomp @g;
      if (@g == 2 && $g[1] =~ /^[0-9a-f]{40}$/) {
        $metaj = "{\"label\": " . $js->($label // "") . ", \"pid\": $$, \"start\": " . time . ", \"top\": "
          . $js->($g[0]) . ", \"sha\": \"$g[1]\"";
        if (open(my $mf, ">", "$metaf.tmp")) { print $mf "$metaj}\n"; close $mf; rename("$metaf.tmp", $metaf) }
      }
      if (opendir(my $md, $q)) {
        for my $f (grep { /^\.meta-\d+$/ } readdir $md) {
          my $m = (stat("$q/$f"))[9]; unlink "$q/$f" if defined $m && time - $m > 86400;
        }
        closedir $md;
      }
    }
    # a waiter the disk holds (its own admission failed) says so beside its ticket: `.disk-<ticket>`, the reason,
    # refreshed at each ask; a waiter behind waiters that are all disk-held may take a free slot when its own
    # admission passes (2026-11-10: a head reserving 30.8 GiB of 25.5 free held 5 fitting waiters for 3 h); the head
    # keeps its place: it clears its marker as soon as the disk fits, and then nobody behind it may pass
    my $mark = sub { "$q/.disk-$me" };
    # the keeper of a ticket: its pid alive and that process started no later than the ticket file was written (+2 s:
    # ps gives whole seconds; the keeper writes its ticket once, after it starts, and a rename keeps the time); a later
    # process that took the pid of a dead keeper is not it. Not the time in the name: a restarted waiter writes its old
    # time into a new ticket. A ticket gone meanwhile, or a start ps cannot give, falls back to the pid alone
    my $keeper = sub {
      my ($p, $t) = @_;
      my $stamp = (stat("$q/$t"))[9];
      return 1 unless defined $stamp;
      my $et = `ps -o etime= -p $p 2>/dev/null`; $et =~ s/\s+//g;
      return 1 if $et eq "";
      my $days = ($et =~ s/^(\d+)-//) ? $1 : 0;
      my $secs = 0; $secs = $secs * 60 + $_ for split /:/, $et;
      return time - ($secs + $days * 86400) <= $stamp + 2;
    };
    # one work take at a time on the heavy slots: true while a held slot (its lock held by its keeper, its info
    # naming class `work`) is a work take; only a work waiter asks. The lock, not the pid: a killed holder that its
    # parent has not reaped still answers kill 0, while its keeper (and the lock) is gone within a second
    my @fh;  # (the lock file of each slot, opened below; declared here for $work_busy)
    # (only while a slot is free: with every slot held the waiter waits as before, and marks nothing)
    my $work_busy = sub {
      return 0 unless defined $pool && $pool eq "heavy" && $orig eq "work";
      my ($free, $work) = (0, 0);
      for my $k (0 .. $n - 1) {
        if (flock($fh[$k], LOCK_EX | LOCK_NB)) { flock($fh[$k], LOCK_UN); $free = 1; next }  # (nobody holds slot k)
        # (a held slot whose info is not written yet, or names a holder that is gone, counts as work: two work
        # takes asking at once would otherwise both take a slot before either wrote its info)
        my @l;
        if (open(my $i, "<", "$dir/$infop$k")) { @l = <$i>; close $i; chomp @l }
        $work = 1 if @l < 5 || $l[0] !~ /^\d+$/ || !kill(0, $l[0]) || $l[4] eq "work";
      }
      return $free && $work;
    };
    my $wmark = sub { "$q/.work-$me" };
    my ($wb, $wlast) = (0, 0);
    my $clear = sub { unlink $mark->() };
    END {
      unlink $ticket if defined $ticket; if (defined $me) { unlink "$q/.disk-$me"; unlink "$q/.work-$me" }
      if (defined $metaj && $metaj ne "" && open(my $mf, ">", "$metaf.tmp")) {
        print $mf "$metaj, \"end\": " . time . "}\n"; close $mf; rename("$metaf.tmp", $metaf);
      }
    }
    # heavy_slot_release ends a holding keeper with TERM: exit so that END runs (the meta gets its end; a waiting
    # keeper sent TERM also clears its ticket now instead of leaving it to the sweep)
    $SIG{TERM} = sub { exit 0 };
    for my $k (0 .. $n - 1) { open($fh[$k], ">>", "$dir/$lock$k") or do { print "error $!\n"; exit 2 } }
    print "pid $$\n";
    my $start = time; my $note = 0; my $best; my $moved = time;
    while (1) {
      my $want = $name->();
      if ($want ne $me && rename($ticket, "$q/$want")) { $clear->(); unlink $wmark->(); $me = $want; $ticket = "$q/$me" }
      opendir(my $dh, $q) or do { print "error $!\n"; exit 2 };
      my @live;
      my @names = readdir $dh;
      for my $t (sort grep { /^\d/ } @names) {
        my ($p) = $t =~ /-(\d+)$/;
        if ($p && ($p == $$ || (kill(0, $p) && $keeper->($p, $t)))) { push @live, $t } else { unlink "$q/$t" }
      }
      # a `.disk-<ticket>` marker whose ticket is gone (its keeper was killed before its END ran) goes with it: it
      # held nothing, but read as a waiter (2026-11-16: one from 11-15 02:26 shown as a 26 h wait)
      my %held = map { $_ => 1 } @live, $me;
      for my $mk (grep { /^\.(?:disk|work)-/ } @names) {
        my ($t) = $mk =~ /^\.(?:disk|work)-(.+?)(?:\.tmp)?$/;
        unlink "$q/$mk" if defined $t && !$held{$t};
      }
      closedir $dh;
      my ($place) = grep { $live[$_] eq $me } 0 .. $#live;
      # may ask for a slot: the head, or a waiter every one before which is held by the disk (a marker fresher than
      # 15 s; a copy of this block from before the markers writes none, so nobody passes it)
      # (or, for a land waiter only, held by the one-work rule: a `.work-<ticket>` marker fresher than 15 s; work
      # waiters keep their order among themselves)
      my $eligible = defined $place && ($place == 0 || !grep {
        my $md = (stat("$q/.disk-$live[$_]"))[9]; my $mw = (stat("$q/.work-$live[$_]"))[9];
        !(($dscript ne "" && defined $md && time - $md <= 15) || ($orig ne "work" && defined $mw && time - $mw <= 15)) } 0 .. $place - 1);
      # a work waiter behind waiters that are all held by the disk or the one-work rule may not pass them, but it is
      # held by the same rule: it asks whether work is busy and marks itself so, never taking a slot (the work order
      # is kept); without the marker the land waiters behind it could not pass (2026-11-24: two work waiters at the
      # head held three land takes ~6 h with a slot free)
      my $wonly = !$eligible && defined $place && $place > 0 && $orig eq "work" && !grep {
        my $md = (stat("$q/.disk-$live[$_]"))[9]; my $mw = (stat("$q/.work-$live[$_]"))[9];
        !(($dscript ne "" && defined $md && time - $md <= 15) || (defined $mw && time - $mw <= 15)) } 0 .. $place - 1;
      if (!$eligible && !$dok) { ($dok, $dlast) = (1, 0); $clear->() }  # (passed by: asks again when it may)
      if ($eligible && defined $dscript && $dscript ne "" && time - $dlast >= 5) {
        $dwhy = `python3 "$dscript" admit "$dir" "$dkey" 2>&1`; $dok = ($? == 0); $dlast = time; chomp $dwhy;
        if ($dok) { $clear->() } elsif (open(my $mf, ">", $mark->() . ".tmp")) { print $mf "$dwhy\n"; close $mf; rename $mark->() . ".tmp", $mark->() }
        $moved = time if !$dok;  # (waiting for disk is not a stalled queue: the head does not give up for it)
      }
      if (($eligible && $dok) || $wonly) {
        $wb = $work_busy->();
        if (!$wb) { unlink $wmark->() }
        elsif (time - $wlast >= 5 && open(my $wf, ">", $wmark->() . ".tmp")) {
          print $wf "one work take at a time\n"; close $wf; rename $wmark->() . ".tmp", $wmark->(); $wlast = time;
        }
      } else { $wb = 0; unlink $wmark->() }
      if ($eligible && $dok && !$wb) {
        for my $k (0 .. $n - 1) {
          next unless flock($fh[$k], LOCK_EX | LOCK_NB);
          $clear->(); unlink $ticket; undef $ticket; unlink $res if $res ne "";
          $0 = "alice-heavy-slot $title slot=$k holder=$parent dirhex=" . unpack("H*", $dir) . " end";
          print "held $k\n"; close(STDOUT);
          sleep 1 while getppid() == $parent;
          exit 0;
        }
      }
      my $w = int(time - $start);
      if ($class eq "work" && $w >= $age) { $class = "land (promoted)" }  # (renamed at the next poll)
      if (defined $place && (!defined $best || $place < $best)) { $best = $place; $moved = time }
      if ($w >= $limit) { unlink $res if $res ne ""; $clear->(); print "timeout\n"; exit 1 }
      if (time - $moved >= $stall) { unlink $res if $res ne ""; $clear->(); print "stalled\n"; exit 1 }
      if ($res ne "" && time - $touched >= 30) { utime(undef, undef, $res); $touched = time }
      if ($w >= $note) { printf "wait %d %d %s%s%s\n", ($place // 0) + 1, $w, $class, $dok ? "" : " disk", $wb ? " worklimit" : ""; $note += 60 }
      sleep 0.2;
      exit 3 if getppid() != $parent;
    }
  ' "$d" "$n" "$limit" "$stall" "$class" "$age" "$queue" "$lock" "$title" "$label" "$rkey" "$hold" "$dscript" "$dkey" "$pool" "$info")
  while IFS= read -r line <&8; do
    case "$line" in
      "pid "*) HEAVY_SLOT_KEEPER=${line#pid } ;;
      "wait "*)
        set -- $line
        case "$2" in 1) k=1st ;; 2) k=2nd ;; 3) k=3rd ;; *) k="$2th" ;; esac
        if [ "${@: -1}" = worklimit ]; then
          echo "heavy slot: $k in the queue, waiting ($3 s): one work take at a time, held by $(heavy_slot_holders "$d")" >&2
        elif [ "${6:-${5:-}}" = disk ]; then
          echo "heavy slot: $k in the queue, waiting for disk space ($3 s): $(python3 "$dscript" admit "$d" "$dkey" 2>&1)" >&2
        else
          echo "heavy slot: waiting ($k in the queue, $3 s) for $(heavy_slot_holders "$d"); ${pool} slot, as $4${5:+ $5}" >&2
        fi
        ;;
      "held "*)
        exec 8<&-
        HEAVY_SLOT_INDEX=${line#held }
        HEAVY_SLOT_INFO="$d/$info$HEAVY_SLOT_INDEX"
        printf '%s\n%s\n%s\n%s\n%s\n' "$$" "$(date +%s)" "$label" "$tool" "$class" > "$HEAVY_SLOT_INFO"
        # the take's reservation, kept by a tracker that samples its target dirs and records the peak when it ends
        if [ -n "$dscript" ]; then
          nohup python3 "$dscript" track "$d" "$dkey" "$$" ${HEAVY_SLOT_DISK_ROOTS:-$PWD} </dev/null >/dev/null 2>&1 7>&- &
        fi
        if [ "$pool" = light ]; then
          ALICE_HEAVY_SLOT_LIGHT_HELD=$$
          export ALICE_HEAVY_SLOT_LIGHT_HELD
        else
          ALICE_HEAVY_SLOT_HELD=$$
          export ALICE_HEAVY_SLOT_HELD
        fi
        return 0
        ;;
      timeout)
        exec 8<&-
        HEAVY_SLOT_WAIT_END=timeout
        echo "heavy slot: waited ${limit}s for $(heavy_slot_holders "$d"); giving up (ALICE_HEAVY_SLOT_TIMEOUT=$limit)" >&2
        return 1
        ;;
      stalled)
        exec 8<&-
        HEAVY_SLOT_WAIT_END=stalled
        echo "heavy slot: no place gained for ${stall}s behind $(heavy_slot_holders "$d"); giving up (ALICE_HEAVY_SLOT_STALL_SECS=$stall)" >&2
        return 1
        ;;
      "error "*)
        exec 8<&-
        echo "heavy slot: cannot open $d/lock: ${line#error }" >&2
        return 1
        ;;
    esac
  done
  exec 8<&-
  echo "heavy slot: the lock keeper stopped (is perl on PATH?)" >&2
  return 1
}
heavy_slot_release() {
  local d f
  d=$(heavy_slot_dir)
  if { [ "${ALICE_HEAVY_SLOT_HELD:-}" = "$$" ] || [ "${ALICE_HEAVY_SLOT_LIGHT_HELD:-}" = "$$" ]; } &&
    [ -n "${HEAVY_SLOT_KEEPER:-}" ]; then
    # the info first: once the keeper is gone the next holder writes its own. Only while it names this shell: when
    # the keeper died first (`pkill -P` on the holder), the slot may already be another holder's, with its info
    f=${HEAVY_SLOT_INFO:-$d/info.${HEAVY_SLOT_INDEX:-}}
    if [ "$(sed -n 1p "$f" 2>/dev/null)" = "$$" ]; then
      rm -f "$f"
    fi
    kill "$HEAVY_SLOT_KEEPER" 2>/dev/null || true
    HEAVY_SLOT_KEEPER=
  fi
}
# takes: one line per take in $ALICE_HEAVY_SLOT_DIR/takes.tsv (UTC time, lane, label, repository, seconds waited,
# seconds held, exit, peak MiB of the whole tree, note). The take that records is the outermost one (its pid is
# HEAVY_SLOT_TAKE_ROOT, set when it gets its slot): it records at its exit, or the watcher or the short wall records
# for it when they kill its tree (a kill -9 runs no exit trap). The peak is the watcher's: the RSS (or footprint) of
# the take's process and every descendant, kept in HEAVY_SLOT_PEAK_FILE as the largest seen. A record that cannot be
# written changes nothing about the take.
heavy_slot_record_take() {
  local rc=$1 peak note=${2:-}
  [ -e "${HEAVY_SLOT_PEAK_FILE:-/nonexistent}.done" ] && return 0
  peak=$(cat "${HEAVY_SLOT_PEAK_FILE:-/dev/null}" 2>/dev/null) || peak=0
  case "$peak" in '' | *[!0-9]*) peak=0 ;; esac
  [ -n "$note" ] || note=$(cat "${HEAVY_SLOT_PEAK_FILE:-/nonexistent}.note" 2>/dev/null) || note=""
  { printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$(date -u +%FT%TZ)" "${HEAVY_SLOT_TAKE_LANE:-}" \
      "${HEAVY_SLOT_TAKE_LABEL:-}" "${HEAVY_SLOT_TAKE_REPO:-}" "${HEAVY_SLOT_TAKE_WAITED:-}" \
      "$(( $(date +%s) - ${HEAVY_SLOT_TAKE_T0:-$(date +%s)} ))" "$rc" "${peak:-}" "$note" \
      >> "$(heavy_slot_dir)/takes.tsv"; } 2>/dev/null || true
  [ -z "${HEAVY_SLOT_PEAK_FILE:-}" ] || : > "$HEAVY_SLOT_PEAK_FILE.done" 2>/dev/null || true
}
# a row for a take that never held a slot (refused at entry, or its wait timed out): lane label repo waited exit note
heavy_slot_record_row() {
  { printf '%s\t%s\t%s\t%s\t%s\t0\t%s\t0\t%s\n' "$(date -u +%FT%TZ)" "$1" "$2" "$3" "$4" "$5" "$6" \
      >> "$(heavy_slot_dir)/takes.tsv"; } 2>/dev/null || true
}
# the process groups a take's processes run in, kept across samples: a child forked twice (its parent gone) leaves
# the tree but keeps its group, so its memory still counts and a cap kill still reaches it. The group of the caller
# (the watcher's own) is never followed: it holds other work. A process that starts a session of its own (setsid)
# leaves both and is not seen. The result is in HEAVY_SLOT_GROUP_TREE (a variable, so the groups persist in the caller).
HEAVY_SLOT_GROUPS=""
heavy_slot_group_tree() {
  local pg own out
  HEAVY_SLOT_GROUP_TREE=$1
  pg=$(ps -A -o pid=,pgid= 2>/dev/null) || return 0
  own=$(ps -o pgid= -p "$$" 2>/dev/null | tr -d ' ')
  # one stream, each line tagged: T the tree, S the snapshot, P pid and group, G a group already followed
  out=$({ printf '%s\n' "$1" | sed 's/^/T /'; printf '%s\n' "$2" | sed 's/^/S /'; printf '%s\n' "$pg" | sed 's/^/P /'
          for g in $HEAVY_SLOT_GROUPS; do printf 'G %s\n' "$g"; done; } | awk -v own="$own" '
    $1 == "T" && $2 != "" { t[$2] = 1; line = $0; sub(/^T /, "", line); tree[++nt] = line; next }
    $1 == "S" && $2 != "" { line = $0; sub(/^S[ ]+[0-9]+[ ]+[0-9]+[ ]+/, "", line); snap[$2] = line; next }
    $1 == "P" && $2 != "" { grp[$2] = $3; next }
    $1 == "G" { g[$2] = 1 }
    END {
      for (p in t) if ((p in grp) && grp[p] != own && grp[p] != "") g[grp[p]] = 1
      printf "G"; for (k in g) printf " %s", k; printf "\n"
      for (i = 1; i <= nt; i++) print tree[i]
      for (p in grp) if ((grp[p] in g) && !(p in t) && (p in snap)) print p, snap[p]
    }')
  HEAVY_SLOT_GROUPS=$(printf '%s\n' "$out" | sed -n '1s/^G//p')
  HEAVY_SLOT_GROUP_TREE=$(printf '%s\n' "$out" | sed '1d')
}
# a kill of a tree that holds the recording take: record it now, its exit trap will not run
heavy_slot_record_kill() {
  [ -n "${HEAVY_SLOT_TAKE_ROOT:-}" ] || return 0
  if printf '%s\n' "$1" | awk -v r="$HEAVY_SLOT_TAKE_ROOT" '$1 == r { found = 1 } END { exit !found }'; then
    heavy_slot_record_take 137 "$2"
    rm -f "${HEAVY_SLOT_PEAK_FILE:-}" "${HEAVY_SLOT_PEAK_FILE:-}.note" 2>/dev/null || true
  elif [ -n "${HEAVY_SLOT_PEAK_FILE:-}" ]; then
    # the recording take outlives this kill and records at its exit: leave it the reason
    printf '%s\n' "$2" > "$HEAVY_SLOT_PEAK_FILE.note" 2>/dev/null || true
  fi
}
# the watcher's peak, kept as the largest any watcher of this take has seen (a nested watcher sees a smaller tree)
heavy_slot_note_peak() {
  local f=${HEAVY_SLOT_PEAK_FILE:-} old
  [ -n "$f" ] || return 0
  # a watcher still sampling after the take recorded would make the peak file again, and the lost-take recorder would
  # then write a second row for the same take (2026-11-14: takes.tsv had each take twice, the second "lost")
  [ -e "$f.done" ] && return 0
  old=$(cat "$f" 2>/dev/null) || old=0
  case "$old" in '' | *[!0-9]*) old=0 ;; esac
  if [ "$1" -gt "$old" ]; then printf '%s\n' "$1" > "$f" 2>/dev/null || true; fi
}
# memory: `heavy_slot_watch <pid> &` sums the RSS of that process and its descendants about once a second
# (ALICE_HEAVY_SLOT_RSS_POLL) and past ALICE_HEAVY_SLOT_RSS_CAP_MIB (default 8192 = 8 GiB) kills the tree (itself
# aside) and prints `[heavy-slot] RSS cap <N>GiB exceeded by <pid> <cmd> (tree <M> MiB)`. It also sums the trees of
# every held slot; past ALICE_HEAVY_SLOT_RSS_TOTAL_MIB (default 20480 = 20 GiB) the watcher whose slot holds the
# largest tree kills its own tree and prints `[heavy-slot] RSS total cap ...` (every slot's watcher looks, so no
# coordinator is needed). It returns once the process is gone. A time limit does not bound memory (a test that loops
# while pushing fills the machine inside its timeout), this does. A `ps` that cannot list the tree turns the cap off
# with a note, not silently.
heavy_slot_cap_ok() {
  case "${ALICE_HEAVY_SLOT_RSS_CAP_MIB:-8192}" in
    '' | *[!0-9]* | 0) echo "heavy slot: ALICE_HEAVY_SLOT_RSS_CAP_MIB must be a positive integer" >&2; return 2 ;;
  esac
  case "${ALICE_HEAVY_SLOT_RSS_TOTAL_MIB:-20480}" in
    '' | *[!0-9]* | 0) echo "heavy slot: ALICE_HEAVY_SLOT_RSS_TOTAL_MIB must be a positive integer" >&2; return 2 ;;
  esac
}
# from a `ps -A -o pid=,ppid=,rss=,comm=` listing on stdin: "<pid> <rss KiB> <command>" for the process $1 and its
# descendants, leaving out $2 and its descendants
heavy_slot_tree_in() {
  awk -v root="$1" -v skip="${2:-}" '
    { pid[NR] = $1; ppid[NR] = $2; rss[NR] = $3; $1 = $2 = $3 = ""; cmd[NR] = substr($0, 4) }
    END {
      in_tree[root] = 1; grew = 1
      while (grew) {
        grew = 0
        for (i = 1; i <= NR; i++)
          if (!(pid[i] in in_tree) && pid[i] != skip && (ppid[i] in in_tree)) { in_tree[pid[i]] = 1; grew = 1 }
      }
      for (i = 1; i <= NR; i++) if (pid[i] in in_tree) print pid[i], rss[i], cmd[i]
    }'
}
heavy_slot_tree() { ps -A -o pid=,ppid=,rss=,comm= | heavy_slot_tree_in "$@"; }
# every process as `<pid> <ppid> <KiB> <comm>`, the KiB being its physical footprint (macOS: proc_pid_rusage
# ri_phys_footprint; Linux: RssAnon + RssShmem + VmSwap) and its RSS where that cannot be read. RSS alone misses memory the
# kernel compressed: on 2026-10-28 a test filling 16 GiB with zeros showed 3 MiB of RSS until the machine stopped
# (the compressor full), and live processes here showed 36 MiB of RSS on a 1.8 GiB footprint. Without python3 it
# is the plain RSS listing (heavy_slot_watch notes that once).
heavy_slot_mem_snapshot() {
  local listing
  listing=$(ps -A -o pid=,ppid=,rss=,comm= 2>/dev/null) || return 1
  if command -v python3 >/dev/null 2>&1; then
    printf '%s\n' "$listing" | python3 -c '
import ctypes, ctypes.util, sys
fp = None
if sys.platform == "darwin":
    try:
        lib = ctypes.CDLL(ctypes.util.find_library("proc") or "/usr/lib/libproc.dylib")
        class RU(ctypes.Structure):
            _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [("f%d" % i, ctypes.c_uint64) for i in range(18)]
        def fp(pid):
            r = RU()
            return r.f7 // 1024 if lib.proc_pid_rusage(pid, 2, ctypes.byref(r)) == 0 else None
    except OSError:
        fp = None
elif sys.platform.startswith("linux"):
    def fp(pid):
        try:
            kb = {}
            for line in open("/proc/%d/status" % pid):
                k, _, v = line.partition(":")
                if k in ("RssAnon", "RssShmem", "VmSwap"):
                    kb[k] = int(v.split()[0])
            # anonymous + shared memory, resident or swapped (zswap included): file pages left out, as the
            # macOS footprint leaves them out
            return sum(kb.values()) if "RssAnon" in kb else None
        except (OSError, ValueError):
            return None
for line in sys.stdin:
    p = line.split(None, 3)
    if len(p) < 3 or not p[0].isdigit():
        continue
    kib = fp(int(p[0])) if fp else None
    print(p[0], p[1], p[2] if kib is None else kib, p[3].rstrip("\n") if len(p) > 3 else "")
' && return 0
  fi
  printf '%s\n' "$listing"
}
# MiB of the process $2 and its descendants (leaving out $3 and its) in a heavy_slot_mem_snapshot listing on stdin
heavy_slot_tree_mib() {
  heavy_slot_tree_in "$1" "${2:-}" | awk '{ s += $2 } END { printf "%d", s / 1024 }'
}
# whether $1 runs (a zombie has ended: a watcher started by the process it watches outlives it until reaped)
heavy_slot_alive() {
  local st
  st=$(ps -o stat= -p "$1" 2>/dev/null) || return 1
  case "$st" in '' | *Z*) return 1 ;; esac
}
heavy_slot_watch() {
  local root=$1 cap="${ALICE_HEAVY_SLOT_RSS_CAP_MIB:-8192}" total_cap="${ALICE_HEAVY_SLOT_RSS_TOTAL_MIB:-20480}" \
    poll="${ALICE_HEAVY_SLOT_RSS_POLL:-1}" d self snap tree sum top f h hsum total largest largest_sum slots \
    largest_new largest_new_sum victim \
    peak=0 samples=0 noted=0
  d=$(heavy_slot_dir)
  self=$(exec sh -c 'echo "$PPID"')
  if kill -0 "$root" 2>/dev/null && ! heavy_slot_alive "$root"; then
    echo "[heavy-slot] note: ps does not show pid $root here, so the memory cap is off" >&2
    return 0
  fi
  if ! command -v python3 >/dev/null 2>&1; then
    echo "[heavy-slot] note: no python3 here, so the memory cap reads RSS (it does not see compressed memory)" >&2
  fi
  while heavy_slot_alive "$root"; do
    snap=$(heavy_slot_mem_snapshot 2>/dev/null) || snap=""
    tree=$(printf '%s\n' "$snap" | heavy_slot_tree_in "$root" "$self" 2>/dev/null) || tree=""
    if [ -z "$tree" ]; then
      if [ "$noted" = 0 ] && heavy_slot_alive "$root"; then
        echo "[heavy-slot] note: ps does not list pid $root here, so the memory cap is off" >&2
        noted=1
      fi
    else
      heavy_slot_group_tree "$tree" "$snap"
      tree=$HEAVY_SLOT_GROUP_TREE
      sum=$(printf '%s\n' "$tree" | awk '{ s += $2 } END { printf "%d", s / 1024 }')
      samples=$((samples + 1))
      if [ "$sum" -gt "$peak" ]; then peak=$sum; heavy_slot_note_peak "$peak"; fi
      if [ "$sum" -gt "$cap" ]; then
        top=$(printf '%s\n' "$tree" | sort -k2,2nr | head -1)
        heavy_slot_record_kill "$tree" rss-cap
        # shellcheck disable=SC2046 # one pid per word
        kill -9 $(printf '%s\n' "$tree" | cut -d" " -f1) 2>/dev/null || true
        echo "[heavy-slot] RSS cap $(awk -v c="$cap" 'BEGIN { printf "%g", c / 1024 }')GiB exceeded by ${top%% *} $(printf '%s\n' "$top" | cut -d" " -f3-) (tree $sum MiB, physical footprint)" >&2
        return 137
      fi
      # every held slot's tree (by its holder), the total, the holder of the largest, and the largest of the
      # slots that have a watcher: `info` without a number is the one slot of a copy of this block from before
      # the slots were numbered (an older generated preflight), which has no watcher, so the watcher of the
      # largest numbered slot stops it when it is the largest
      total=0 largest="" largest_sum=-1 largest_new="" largest_new_sum=-1 slots=0
      for f in $(heavy_slot_live "$d" | awk '{ print "keeper:" $2 }') "$d/info"; do
        case "$f" in keeper:*) h=${f#keeper:} ;; *) h=$(sed -n 1p "$f" 2>/dev/null) || continue ;; esac
        [ -n "$h" ] && kill -0 "$h" 2>/dev/null || continue
        hsum=$(printf '%s\n' "$snap" | heavy_slot_tree_mib "$h")
        total=$((total + hsum)) slots=$((slots + 1))
        if [ "$hsum" -gt "$largest_sum" ]; then largest=$h largest_sum=$hsum; fi
        if [ "$f" != "$d/info" ] && [ "$hsum" -gt "$largest_new_sum" ]; then largest_new=$h largest_new_sum=$hsum; fi
      done
      if [ "$total" -gt "$total_cap" ] && [ -n "$largest" ]; then
        victim=""
        if [ "$largest" = "${ALICE_HEAVY_SLOT_HELD:-}" ]; then
          victim=$tree
        elif [ "$largest" = "$(sed -n 1p "$d/info" 2>/dev/null)" ] && [ "$largest_new" = "${ALICE_HEAVY_SLOT_HELD:-}" ]; then
          victim=$(printf '%s\n' "$snap" | heavy_slot_tree_in "$largest")
        fi
        if [ -n "$victim" ]; then
          top=$(printf '%s\n' "$victim" | sort -k2,2nr | head -1)
          heavy_slot_record_kill "$victim" rss-total-cap
          # shellcheck disable=SC2046 # one pid per word
          kill -9 $(printf '%s\n' "$victim" | cut -d" " -f1) 2>/dev/null || true
          echo "[heavy-slot] RSS total cap $(awk -v c="$total_cap" 'BEGIN { printf "%g", c / 1024 }')GiB exceeded ($total MiB in $slots slots), killed the largest tree ${top%% *} $(printf '%s\n' "$top" | cut -d" " -f3-) ($largest_sum MiB)" >&2
          [ "$largest" = "${ALICE_HEAVY_SLOT_HELD:-}" ] && return 137
        fi
      fi
    fi
    sleep "$poll"
  done
  if [ "${ALICE_HEAVY_SLOT_RSS_REPORT:-}" = 1 ]; then echo "[heavy-slot] RSS peak $peak MiB over $samples samples" >&2; fi
  return 0
}
# --- heavy slot (end) ---
heavy_slot_acquire "$(basename "$PWD")" preflight || exit 1
gh_files=$(mktemp -d)
gh_local=0
[ -z "${GITHUB_ENV:-}" ] && gh_local=1
export GITHUB_OUTPUT="${GITHUB_OUTPUT:-$gh_files/output}" GITHUB_STEP_SUMMARY="${GITHUB_STEP_SUMMARY:-$gh_files/summary}"
export RUNNER_TEMP="${RUNNER_TEMP:-$gh_files/runner-temp}"
mkdir -p "$RUNNER_TEMP"
trap 'heavy_slot_release; rm -rf "$gh_files"' EXIT
# gh_step <job>: this job's $GITHUB_ENV / $GITHUB_PATH, with what its earlier steps wrote loaded
gh_step() {
  [ "$gh_local" = 1 ] || return 0
  export GITHUB_ENV="$gh_files/$1.env" GITHUB_PATH="$gh_files/$1.path"
  touch "$GITHUB_ENV" "$GITHUB_PATH"
  local line
  while IFS= read -r line || [ -n "$line" ]; do
    case "$line" in
      '') ;;
      *'<<'*) echo "preflight: a multi-line \$GITHUB_ENV value is not reproduced here: $line" >&2; return 1 ;;
      [A-Za-z_]*=*) export "${line%%=*}=${line#*=}" ;;
      *) echo "preflight: not a NAME=value line in \$GITHUB_ENV: $line" >&2; return 1 ;;
    esac
  done < "$GITHUB_ENV"
  while IFS= read -r line || [ -n "$line" ]; do [ -n "$line" ] && PATH="$line:$PATH"; done < "$GITHUB_PATH"
  export PATH
}
heavy_slot_cap_ok || exit 2
heavy_slot_watch "$$" >/dev/null &

quick=0
[[ "${1:-}" == "--quick" ]] && quick=1

step() { printf '\n\033[1;34m== %s\033[0m\n' "$*"; }
# `cargo clippy` reuses fresh `cargo check` artifacts and then lints nothing;
# touching the crate roots invalidates only this repo's fingerprints.
relint() { git ls-files | grep -E '(^|/)src/(lib|main)\.rs$' | xargs -r touch; }
need() { command -v "$1" >/dev/null 2>&1 || { echo "missing tool: $1 ($2)" >&2; exit 1; }; }
has_toolchain() { grep -q "^$1" <<<"$(rustup toolchain list)"; }

# Steps CI runs that this file cannot reproduce locally (they can only fail remotely):
#   - ci.yml:frame-targets:Add the wasm32 and iOS simulator targets (no cargo / grep)
#   - ci.yml:frame-targets:Install wasmtime (no cargo / grep)
#   - ci.yml:clippy:Identifier moves (the release's sibling checkouts) (needs network / runner-only)
#   - ci.yml:gpu-parity:Install Mesa software Vulkan (lavapipe) (needs network / runner-only)
#   - ci.yml:wiring-guard: uses actions/setup-python@v6 (an action this file cannot run)
#   - ci.yml:wiring-guard:ALICE-Law G11 self-check (the four G11 checks at the pinned revision) (no cargo / grep)
#   - ci.yml:docs: uses actions/setup-python@v6 (an action this file cannot run)
#   - ci.yml:docs:conformance requirements (mpmath) (no cargo / grep)
#   - security-audit.yml:changes:decide (reads AFTER, BEFORE, CREATED, EVENT, FORCED, PR_BASE, PR_HEAD, a value only the runner has)
#   - security-audit.yml:gate:gate (reads NEEDS, a value only the runner has)
#   - fuzz.yml:changes:decide (reads AFTER, BEFORE, CREATED, EVENT, FORCED, PR_BASE, PR_HEAD, a value only the runner has)
#   - fuzz.yml:fuzz:Install cargo-fuzz [target=fuzz_lol_parse] (needs network / runner-only)
#   - fuzz.yml:fuzz:Set fuzz duration [target=fuzz_lol_parse] (no cargo / grep)
#   - fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_lol_parse] (runner-only (open-ended or unprovable-bounded fuzz run))
#   - fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_lol_parse] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Report crash [target=fuzz_lol_parse] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Install cargo-fuzz [target=fuzz_lol_to_wgsl] (needs network / runner-only)
#   - fuzz.yml:fuzz:Set fuzz duration [target=fuzz_lol_to_wgsl] (no cargo / grep)
#   - fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_lol_to_wgsl] (runner-only (open-ended or unprovable-bounded fuzz run))
#   - fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_lol_to_wgsl] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Report crash [target=fuzz_lol_to_wgsl] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Install cargo-fuzz [target=fuzz_lol_eval] (needs network / runner-only)
#   - fuzz.yml:fuzz:Set fuzz duration [target=fuzz_lol_eval] (no cargo / grep)
#   - fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_lol_eval] (runner-only (open-ended or unprovable-bounded fuzz run))
#   - fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_lol_eval] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Report crash [target=fuzz_lol_eval] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Install cargo-fuzz [target=fuzz_lol_emit_parity] (needs network / runner-only)
#   - fuzz.yml:fuzz:Set fuzz duration [target=fuzz_lol_emit_parity] (no cargo / grep)
#   - fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_lol_emit_parity] (runner-only (open-ended or unprovable-bounded fuzz run))
#   - fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_lol_emit_parity] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Report crash [target=fuzz_lol_emit_parity] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Install cargo-fuzz [target=fuzz_layout_decode] (needs network / runner-only)
#   - fuzz.yml:fuzz:Set fuzz duration [target=fuzz_layout_decode] (no cargo / grep)
#   - fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_layout_decode] (runner-only (open-ended or unprovable-bounded fuzz run))
#   - fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_layout_decode] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Report crash [target=fuzz_layout_decode] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Install cargo-fuzz [target=fuzz_rule_law_read] (needs network / runner-only)
#   - fuzz.yml:fuzz:Set fuzz duration [target=fuzz_rule_law_read] (no cargo / grep)
#   - fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_rule_law_read] (runner-only (open-ended or unprovable-bounded fuzz run))
#   - fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_rule_law_read] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Report crash [target=fuzz_rule_law_read] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Install cargo-fuzz [target=fuzz_world_law_read] (needs network / runner-only)
#   - fuzz.yml:fuzz:Set fuzz duration [target=fuzz_world_law_read] (no cargo / grep)
#   - fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_world_law_read] (runner-only (open-ended or unprovable-bounded fuzz run))
#   - fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_world_law_read] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:fuzz:Report crash [target=fuzz_world_law_read] (its `if:` runs on what happened earlier on the runner)
#   - fuzz.yml:gate:gate (reads NEEDS, a value only the runner has)
#   - conformance.yml:changes:decide (reads AFTER, BEFORE, CREATED, EVENT, FORCED, PR_BASE, PR_HEAD, a value only the runner has)
#   - conformance.yml:corpus: uses actions/setup-python@v6 (an action this file cannot run)
#   - conformance.yml:corpus:conformance requirements (mpmath, pinned) (no cargo / grep)
#   - conformance.yml:rules: uses actions/setup-python@v6 (an action this file cannot run)
#   - conformance.yml:rules:conformance requirements (mpmath, pinned) (no cargo / grep)
#   - conformance.yml:gate:gate (reads NEEDS, a value only the runner has)
#   - eol.yml:eol: uses actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97 (an action this file cannot run)
#   - g3-ir.yml:changes:decide (reads AFTER, BEFORE, CREATED, EVENT, FORCED, PR_BASE, PR_HEAD, a value only the runner has)
#   - g3-ir.yml:ir:Targets for the pinned toolchain [target=x86_64-unknown-linux-gnu] (no cargo / grep)
#   - g3-ir.yml:ir:No negated fma result in alice-lol's release IR [target=x86_64-unknown-linux-gnu] (its `if:` runs on what happened earlier on the runner)
#   - g3-ir.yml:ir:Targets for the pinned toolchain [target=aarch64-unknown-linux-gnu] (no cargo / grep)
#   - g3-ir.yml:ir:No negated fma result in alice-lol's release IR [target=aarch64-unknown-linux-gnu] (its `if:` runs on what happened earlier on the runner)
#   - g3-ir.yml:gate:gate (reads NEEDS, a value only the runner has)
#   - grid-teeth-check.yml:changes:decide (reads AFTER, BEFORE, CREATED, EVENT, FORCED, PR_BASE, PR_HEAD, a value only the runner has)
#   - grid-teeth-check.yml:gate:gate (reads NEEDS, a value only the runner has)
#   - law-readme-block.yml:check:ALICE-Law at the pinned revision (needs network / runner-only)
#   - law-readme-block.yml:check:Check the block (no cargo / grep)
#   - public-text.yml:public-text: uses actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97 (an action this file cannot run)
#   - public-text.yml:public-text:Public text (tree at HEAD, then the pushed commits) (reads BEFORE, PR_BASE, a value only the runner has)
#   - quality-deep.yml:mutants:Summary + gate (missed must be 0) [shard=0] (needs network / runner-only)
#   - quality-deep.yml:mutants:Summary + gate (missed must be 0) [shard=1] (needs network / runner-only)
#   - quality-deep.yml:mutants:Summary + gate (missed must be 0) [shard=2] (needs network / runner-only)
#   - quality-deep.yml:mutants:Summary + gate (missed must be 0) [shard=3] (needs network / runner-only)
#   - release-profile.yml:changes:decide (reads AFTER, BEFORE, CREATED, EVENT, FORCED, PR_BASE, PR_HEAD, a value only the runner has)
#   - release-profile.yml:gate:gate (reads NEEDS, a value only the runner has)
#   - semver-checks.yml:changes:decide (reads AFTER, BEFORE, CREATED, EVENT, FORCED, PR_BASE, PR_HEAD, a value only the runner has)
#   - semver-checks.yml:semver-checks:Rust toolchain (rust-toolchain.toml) (no cargo / grep)
#   - semver-checks.yml:gate:gate (reads NEEDS, a value only the runner has)
#   - ui-collector.yml:changes:decide (reads AFTER, BEFORE, CREATED, EVENT, FORCED, PR_BASE, PR_HEAD, a value only the runner has)
#   - ui-collector.yml:collector: uses actions/setup-node@a0853c24544627f65ddf259abe73b1d18a591444 (an action this file cannot run)
#   - ui-collector.yml:collector:Playwright and its headless Chromium (outside the repository) (no cargo / grep)
#   - ui-collector.yml:collector:collect.test.mjs (fewer than MIN_TESTS passing fails) (needs network / runner-only)
#   - ui-collector.yml:gate:gate (reads NEEDS, a value only the runner has)

need actionlint "brew install actionlint"
need cargo-audit "cargo install cargo-audit --locked"
need cargo-deny "cargo install cargo-deny --locked"
need cargo-machete "cargo install cargo-machete --locked"
has_toolchain 1.90 || { echo "missing toolchain 1.90 (rustup toolchain install 1.90)" >&2; exit 1; }
has_toolchain nightly-2026-09-26 || { echo "missing toolchain nightly-2026-09-26 (rustup toolchain install nightly-2026-09-26)" >&2; exit 1; }
command -v python >/dev/null 2>&1 || python() { python3 "$@"; }
preflight_paths() {
  python3 -c '
import json, re, subprocess, sys
kind, pats = sys.argv[1], json.loads(sys.argv[2])
def rx(p):
    out, i = "", 0
    while i < len(p):
        if p.startswith("**", i): out, i = out + ".*", i + 2
        elif p[i] == "*": out, i = out + "[^/]*", i + 1
        elif p[i] == "?": out, i = out + "[^/]", i + 1
        else: out, i = out + re.escape(p[i]), i + 1
    return re.compile(out + "$")
def hit(path, ps):
    r = False
    for p in ps:
        if p.startswith("!"):
            if rx(p[1:]).match(path): r = False
        elif rx(p).match(path): r = True
    return r
b = subprocess.run(["git", "merge-base", "HEAD", "origin/main"], capture_output=True, text=True).stdout.strip()
if not b: sys.exit(0)
files = set()
for a in (["git", "diff", "--name-only", b, "HEAD"], ["git", "diff", "--name-only", "HEAD"]):
    files |= set(subprocess.run(a, capture_output=True, text=True).stdout.split())
sys.exit(0 if (any(hit(f, pats) for f in files) if kind == "paths" else any(not hit(f, pats) for f in files)) else 1)
' "$1" "$2"
}

step "ci.yml / test: Build"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build )
)

step "ci.yml / test: Frame law (alice-lol-ui serde, lib + command on measured reports)"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; scripts/ui_frame_tests.sh )
)

step "ci.yml / test: Law oracles (each target ran at least one test)"
(
  gh_step ci.yml.test
(
  export CARGO_TERM_COLOR="always"
  scripts/law_tests.sh list
  python3 scripts/law_tests_from_log.py default "$RUNNER_TEMP/cargo-test.log"
)
)

step "ci.yml / test: Law oracles (crypto-calls, rule laws with the call)"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; scripts/law_tests.sh crypto )
)

step "ci.yml / test: Law oracles (physics, each target ran at least one test)"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; python3 scripts/law_tests_from_log.py physics "$RUNNER_TEMP/cargo-test.log" )
)

step "ci.yml / test: Law oracles (llm-bridge, each target ran at least one test)"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; python3 scripts/law_tests_from_log.py llm-bridge "$RUNNER_TEMP/cargo-test.log" )
)

step "ci.yml / test: Src-gap tests still fail (docs/wiring-debt.md)"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; python3 scripts/src_gap_check.py --run )
)

step "ci.yml / test: Build examples"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build --examples )
)

step "ci.yml / test: Probes (audit laws, implemented with law_input)"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; python3 conformance/check_probes.py --kind reader --laws gate_compares_nonzero,identifier_feature_independent,lint_bans_include,no_such_law,decl_probe,floor_probe -- "${CARGO_TARGET_DIR:-target}"/debug/examples/audit_conformance )
)

step "ci.yml / test: Law-file line fuzz (Rust vs reference)"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; python3 conformance/law_line_fuzz.py --pairs 150 -- python3 conformance/ref_impl.py -- "${CARGO_TARGET_DIR:-target}"/debug/examples/audit_conformance )
)

step "ci.yml / test: Build [features=--features llm-bridge]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build --features llm-bridge )
)

step "ci.yml / test: Build examples [features=--features llm-bridge]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build --examples --features llm-bridge )
)

step "ci.yml / test: Build [features=--features glsl,wgsl,hlsl]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build --features glsl,wgsl,hlsl )
)

step "ci.yml / test: Build examples [features=--features glsl,wgsl,hlsl]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build --examples --features glsl,wgsl,hlsl )
)

step "ci.yml / test: Build [features=--features physics]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build --features physics )
)

step "ci.yml / test: Build examples [features=--features physics]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build --examples --features physics )
)

step "ci.yml / test: Build [features=--features roblox]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build --features roblox )
)

step "ci.yml / test: Build examples [features=--features roblox]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo build --examples --features roblox )
)

step "ci.yml / frame-targets: Frame oracle on wasm32-wasip1 and the iOS simulator"
(
  gh_step ci.yml.frame-targets
( export CARGO_TERM_COLOR="never"; scripts/frame_targets.sh all )
)

step "ci.yml / clippy: Clippy"
(
  gh_step ci.yml.clippy
relint
( export CARGO_TERM_COLOR="always"; cargo clippy --workspace --all-targets --all-features -- -D warnings -D clippy::pedantic -D clippy::nursery )
)

step "ci.yml / clippy: Upstream previous identifiers (test, then whole-list uses only)"
(
  gh_step ci.yml.clippy
(
  export CARGO_TERM_COLOR="always"
  python3 scripts/test_upstream_previous_ids_check.py
  python3 scripts/upstream_previous_ids_check.py
)
)

step "ci.yml / clippy: Identifier moves (tests)"
(
  gh_step ci.yml.clippy
( export CARGO_TERM_COLOR="always"; python3 scripts/test_id_move_check.py )
)

step "ci.yml / clippy: Lock sources and agreement across workspaces (test, then check)"
(
  gh_step ci.yml.clippy
(
  export CARGO_TERM_COLOR="always"
  python3 scripts/test_lock_sources_check.py
  python3 scripts/lock_sources_check.py
)
)

step "ci.yml / clippy: Identifier moves (the release compared with)"
(
  gh_step ci.yml.clippy
( export CARGO_TERM_COLOR="always"; echo "crate=$(python3 scripts/id_move_check.py --print-base)" >> "$GITHUB_OUTPUT" )
)

step "ci.yml / clippy: Identifier moves (against the published release)"
(
  gh_step ci.yml.clippy
( export CARGO_TERM_COLOR="always"; python3 scripts/id_move_check.py )
)

step "ci.yml / registry-consumer: license-check (各 crate の package の一覧に LICENSE-Proprietary / TRADEMARK_NOTICE)"
(
  gh_step ci.yml.registry-consumer
( export CARGO_TERM_COLOR="always"; python3 scripts/license_check.py --package )
)

step "ci.yml / registry-consumer: registry consumer の patch の組 = package_integrity.py --patches"
(
  gh_step ci.yml.registry-consumer
(
  export CARGO_TERM_COLOR="always"
  python3 scripts/package_integrity.py --member alice-lol --patches > target/patches-fresh.txt
  diff -u target/patches-fresh.txt target/registry-consumer/patches.txt
  echo "patch set: $(grep -c . target/patches-fresh.txt || true) blocked dependency patch(es), same in both"
)
)

step "ci.yml / checker-tests: README ALICE-Law block preflight check (tests)"
(
  gh_step ci.yml.checker-tests
( export CARGO_TERM_COLOR="always"; python3 scripts/test_law_readme_block_check.py )
)

step "ci.yml / checker-tests: README ALICE-Law block names the pinned revision"
(
  gh_step ci.yml.checker-tests
( export CARGO_TERM_COLOR="always"; python3 scripts/law_readme_block_check.py )
)

step "ci.yml / checker-tests: package-integrity oracle (検査器自身の試験)"
(
  gh_step ci.yml.checker-tests
( export CARGO_TERM_COLOR="always"; python3 scripts/test_package_integrity.py )
)

step "ci.yml / fmt: Check formatting"
(
  gh_step ci.yml.fmt
( export CARGO_TERM_COLOR="always"; cargo fmt -- --check )
)

step "ci.yml / msrv: Check (workspace, all features)"
(
  gh_step ci.yml.msrv
( export CARGO_TERM_COLOR="always"; cargo +1.90 check --workspace --all-targets --all-features )
)

step "ci.yml / sdf-writers: alice-sdf writers (tests, then the check)"
(
  gh_step ci.yml.sdf-writers
(
  export CARGO_TERM_COLOR="always"
  python3 scripts/test_sdf_writers.py
  python3 scripts/sdf_writers.py
)
)

step "ci.yml / sdf-writers: g7 boundaries (tests, then the check)"
(
  gh_step ci.yml.sdf-writers
(
  export CARGO_TERM_COLOR="always"
  python3 scripts/test_g7_boundaries.py
  python3 scripts/g7_boundaries.py
)
)

step "ci.yml / doc-programs: Programs in the documents (parse, grammar, closed export under 1M triangles, resolved at the export resolution)"
(
  gh_step ci.yml.doc-programs
( export CARGO_TERM_COLOR="always"; scripts/cargo_test_nonzero.sh --release -p alice-lol --features llm-bridge --test doc_programs -- --include-ignored )
)

step "ci.yml / doc-programs: Argument kinds (an H argument grows the shape by twice its change, an L argument does not)"
(
  gh_step ci.yml.doc-programs
( export CARGO_TERM_COLOR="always"; scripts/cargo_test_nonzero.sh --release -p alice-lol --test args_kinds -- --include-ignored )
)

step "ci.yml / wiring-guard: wiring-guard oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_wiring_guard.py )
)

step "ci.yml / wiring-guard: wiring-guard (新規の未配線 / 理由の無い dead_code が無い)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/wiring_guard.py )
)

step "ci.yml / wiring-guard: src-gap oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_src_gap_check.py )
)

step "ci.yml / wiring-guard: src-gap (src gap の ignore と docs/wiring-debt.md の行が対応する)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/src_gap_check.py )
)

step "ci.yml / wiring-guard: reader-tokens oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_reader_tokens_check.py )
)

step "ci.yml / wiring-guard: reader-tokens (規則の Law の reader は空白とタブだけで区切る)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/reader_tokens_check.py )
)

step "ci.yml / wiring-guard: check-pipe-grep-q oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_check_pipe_grep_q.py )
)

step "ci.yml / wiring-guard: check-pipe-grep-q (scripts と workflow の pipe が grep -q で終わらない、0 件は fail)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/check_pipe_grep_q.py )
)

step "ci.yml / wiring-guard: g2-sites oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_g2_sites.py )
)

step "ci.yml / wiring-guard: g2-sites (Law の max / min を呼ぶ library の関数が全て scripts/g2_sites.toml に tie 試験か理由つきで載っている)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/g2_sites.py )
)

step "ci.yml / wiring-guard: template-sizes (形の検査に使う、各部品テンプレートの印刷する大きさの表が parser と spec の既定値に一致している)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/gen_template_sizes.py --check )
)

step "ci.yml / wiring-guard: rule-limits manifest oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_gen_rule_limits.py )
)

step "ci.yml / wiring-guard: rule-limits manifest (conformance/rule-limits.toml から生成した境界の manifest と fuzz の seed が今の表のもの)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/gen_rule_limits.py --check )
)

step "ci.yml / wiring-guard: parser-no-direct-validating-builders oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_parser_no_direct_validating_builders.py )
)

step "ci.yml / wiring-guard: parser-no-direct-validating-builders (parser は validate() 付き infallible builder を直接呼ばない)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/parser_no_direct_validating_builders.py )
)

step "ci.yml / wiring-guard: runtime-keywords oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_runtime_keywords.py )
)

step "ci.yml / wiring-guard: runtime-keywords (parser の keyword dispatch と syntax_table.rs の SDF_SYNTAX が一致)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/runtime_keywords.py )
)

step "ci.yml / wiring-guard: gen-gbnf oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_gen_gbnf.py )
)

step "ci.yml / wiring-guard: gen-gbnf (lol.gbnf と配布用の写しが language/constructs.toml から生成したものと一致)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/gen_gbnf.py --check )
)

step "ci.yml / wiring-guard: gen-units-doc oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_gen_units_doc.py )
)

step "ci.yml / wiring-guard: gen-units-doc (文書の単位の段落が language/constructs.toml の unit 表から生成したものと一致)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/gen_units_doc.py --check )
)

step "ci.yml / wiring-guard: lock-single-version oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_lock_single_version.py )
)

step "ci.yml / wiring-guard: lock-single-version (alice-* が 2 版以上 lock に入っていない)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/lock_single_version.py )
)

step "ci.yml / wiring-guard: alice-dup-check oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/alice_dup_check.py --self-test )
)

step "ci.yml / wiring-guard: alice-dup-check (alice-* が 1 つの build に 2 つ link されない、版と取得元の両方、fuzz/ を含む)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/alice_dup_check.py . fuzz )
)

step "ci.yml / wiring-guard: det-math-guard oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_det_math_guard.py )
)

step "ci.yml / wiring-guard: det-math-guard (判定経路に platform 依存の超越関数が無い)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/det_math_guard.py )
)

step "ci.yml / wiring-guard: fma-guard の format (独自の workspace なので repository 全体の cargo fmt に入らない)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; cargo fmt --manifest-path tools/no-outer-fneg-of-fma/Cargo.toml -- --check )
)

step "ci.yml / wiring-guard: fma-guard (syn AST、mul_add の結果全体を negate する形が無い、主検査)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; cargo run --quiet --locked --release --manifest-path tools/no-outer-fneg-of-fma/Cargo.toml -- --root . )
)

step "ci.yml / wiring-guard: fma-guard oracle (regex 版、副検査、検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_no_outer_fneg_of_fma.py )
)

step "ci.yml / wiring-guard: fma-guard (regex 版、副検査、安価な独立経路として併走)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/no_outer_fneg_of_fma.py )
)

step "ci.yml / wiring-guard: clippy-lib oracle (生成物一致 + canary、検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
relint
( export CARGO_TERM_COLOR="always"; python scripts/test_clippy_lib_gate.py )
)

step "ci.yml / wiring-guard: clippy-lib (lib 専用 clippy 設定の生成物一致 + canary)"
(
  gh_step ci.yml.wiring-guard
relint
( export CARGO_TERM_COLOR="always"; python scripts/clippy_lib_gate.py )
)

step "ci.yml / wiring-guard: hash-iter canary (clippy::iter_over_hash_type が for の hash 反復で出る、ALICE-Law G10)"
(
  gh_step ci.yml.wiring-guard
(
  export CARGO_TERM_COLOR="always"
  python scripts/test_hash_iter_canary.py
  python scripts/hash_iter_canary.py
)
)

step "ci.yml / wiring-guard: clippy-lib (alice-lol、lib のみ、examples/tests/benches は既存どおり std のまま許容)"
(
  gh_step ci.yml.wiring-guard
relint
( export CARGO_TERM_COLOR="always" CLIPPY_CONF_DIR=".github/clippy-lib"; cargo clippy --quiet -p alice-lol --lib --all-features -- -D clippy::disallowed_methods -D clippy::disallowed_macros -D clippy::disallowed_types -D clippy::iter_over_hash_type )
)

step "ci.yml / wiring-guard: clippy-lib (alice-lol 以外の workspace 全体、lib+bins+examples)"
(
  gh_step ci.yml.wiring-guard
relint
( export CARGO_TERM_COLOR="always" CLIPPY_CONF_DIR=".github/clippy-lib"; cargo clippy --quiet --workspace --exclude alice-lol --lib --bins --examples --all-features -- -D clippy::disallowed_methods -D clippy::disallowed_macros -D clippy::disallowed_types -D clippy::iter_over_hash_type )
)

step "ci.yml / wiring-guard: det-math-minmax-blob-sync oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_det_math_minmax_blob_sync.py )
)

step "ci.yml / wiring-guard: det-math-minmax-blob-sync (alice-lol の det_math max/min が alice-physics の実装と一致する)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/det_math_minmax_blob_sync.py )
)

step "ci.yml / wiring-guard: disallowed-methods-allow-reasons oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_disallowed_methods_allow_reasons.py )
)

step "ci.yml / wiring-guard: disallowed-methods-allow-reasons (個別 allow の reason が既知 prefix + 隠れた libm 呼び出し無し)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/disallowed_methods_allow_reasons.py )
)

step "ci.yml / wiring-guard: raw-minmax-manifest oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_raw_minmax_manifest.py )
)

step "ci.yml / wiring-guard: raw-minmax-manifest (raw_minmax_here!() を呼ぶ module を一覧する、G2、drift 検知)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/raw_minmax_manifest.py )
)

step "ci.yml / wiring-guard: libm-hidden-check oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_libm_hidden_check.py )
)

step "ci.yml / wiring-guard: libm-hidden-check (disallowed_methods の allow を全部外し、libm が src/ scope に漏れていないか clippy で検査)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/libm_hidden_check.py )
)

step "ci.yml / wiring-guard: macro kinds (macro の全 keyword を試験 file が持つ)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/macro_kinds.py --check )
)

step "ci.yml / wiring-guard: g7 macro pairing (別の識別子の alice-lol-macro で展開した lol! は両方の識別子を名指して compile できない、ALICE-Law G7)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/g7_macro_pairing.py )
)

step "ci.yml / wiring-guard: fuzz-runs oracle (fuzz の log の検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_fuzz_runs.py )
)

step "ci.yml / wiring-guard: release-roster oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_release_roster.py )
)

step "ci.yml / wiring-guard: release-roster (公開できる crate は 0、library の 3 crate の写しが一致)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/release_roster.py )
)

step "ci.yml / wiring-guard: release-siblings oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_release_siblings.py )
)

step "ci.yml / wiring-guard: release-siblings (隣の repo への path 依存がそれぞれ Cargo.lock に 1 版あり、その版の tag がある)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/release_siblings.py )
)

step "ci.yml / wiring-guard: alice-siblings oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_alice_siblings_check.py )
)

step "ci.yml / wiring-guard: alice-siblings (隣の repo が .github/alice-siblings の commit にある、workspace の全 member の manifest の path 依存が一覧と一致)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/alice_siblings_check.py )
)

step "ci.yml / wiring-guard: entropy-deps oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_entropy_deps_guard.py )
)

step "ci.yml / wiring-guard: entropy-deps (library の 3 crate の依存に乱数・UUID・時刻の crate が無い、ALICE-Law G10)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/entropy_deps_guard.py )
)

step "ci.yml / wiring-guard: release-leg oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_release_leg_check.py )
)

step "ci.yml / wiring-guard: release-leg (release-profile.yml が aarch64 の release で Law の試験を走らせ、path filter が Law の試験の member を含む、ALICE-Law G5)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/release_leg_check.py )
)

step "ci.yml / wiring-guard: root-artifacts (検査器の試験 + ルート直下に mesh の書き出しを追跡していない)"
(
  gh_step ci.yml.wiring-guard
(
  export CARGO_TERM_COLOR="always"
  python scripts/test_root_artifacts.py
  python scripts/root_artifacts.py
)
)

step "ci.yml / wiring-guard: license-check oracle (検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/test_license_check.py )
)

step "ci.yml / wiring-guard: license-check (各 crate の license が LicenseRef-Proprietary で、各 crate が LICENSE-Proprietary / TRADEMARK_NOTICE を持つ)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; python scripts/license_check.py )
)

step "ci.yml / wiring-guard: Build configuration guard (G14, tests and check)"
(
  gh_step ci.yml.wiring-guard
(
  export CARGO_TERM_COLOR="always"
  python scripts/test_build_config_guard.py
  python scripts/build_config_guard.py
  python scripts/test_build_flags_check.py
  python scripts/test_run_tests.py
  python scripts/test_cargo_test_nonzero.py
  python scripts/test_sdf_writers.py
)
)

step "ci.yml / wiring-guard: Shared files equal ALICE-Law's table"
(
  gh_step ci.yml.wiring-guard
(
  export CARGO_TERM_COLOR="always"
  python3 scripts/test_shared_files.py
  scripts/shared_files.sh
)
)

step "ci.yml / wiring-guard: G11 table matches the declared gates"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; scripts/g11_table.sh )
)

step "ci.yml / wiring-guard: Effective rustc flags (G14)"
(
  gh_step ci.yml.wiring-guard
(
  export CARGO_TERM_COLOR="always"
  python3 scripts/build_flags_check.py --crate alice_lol -- cargo check --release --lib -p alice-lol
  python3 scripts/build_flags_check.py --crate alice_lol -- cargo check --release --lib -p alice-lol --all-features
  python3 scripts/build_flags_check.py --crate alice_lol -- cargo check --release --lib -p alice-lol --no-default-features
)
)

step "ci.yml / docs: readme_sync oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_readme_sync.py )
)

step "ci.yml / docs: readme_sync (README とコードの一致)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/readme_sync.py --check )
)

step "ci.yml / docs: doc_numbers oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_doc_numbers.py )
)

step "ci.yml / docs: doc_numbers (文書の件数・計測値とコードの一致、scripts/doc_numbers.toml)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/doc_numbers.py )
)

step "ci.yml / docs: docs_lint oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_docs_lint.py )
)

step "ci.yml / docs: docs_lint (CHANGELOG の構造、README の例)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/docs_lint.py --check )
)

step "ci.yml / docs: tracked_binaries oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_tracked_binaries.py )
)

step "ci.yml / docs: tracked_binaries (build した library と実行形式を追跡していない、例外は .github/tracked-binaries.txt、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/tracked_binaries.py )
)

step "ci.yml / docs: libm_dependency_guard oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_libm_dependency_guard.py )
)

step "ci.yml / docs: libm_dependency_guard (libm の直接依存には clippy.toml の libm の path の禁止と scripts/libm_ban_check.py が要る、manifest 0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/libm_dependency_guard.py )
)

step "ci.yml / docs: law_corners oracle (corner 生成器と corpus 被覆検査器の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_law_corners.py )
)

step "ci.yml / docs: law_corners (laws/spike の全 law file から corner を列挙、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/law_corners.py laws/spike )
)

step "ci.yml / docs: line_split_guard oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_line_split_guard.py )
)

step "ci.yml / docs: line_split_guard (law file の読み手は LF だけで行を分ける)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/line_split_guard.py )
)

step "ci.yml / docs: workflow_pipefail oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_workflow_pipefail.py )
)

step "ci.yml / docs: workflow_pipefail (pipe する step は pipefail で走る)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/workflow_pipefail.py )
)

step "ci.yml / docs: workflow_concurrency oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_workflow_concurrency.py )
)

step "ci.yml / docs: workflow_concurrency (branch の push で走る workflow に concurrency、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/workflow_concurrency.py )
)

step "ci.yml / docs: workflow_tool_pins oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_workflow_tool_pins.py )
)

step "ci.yml / docs: workflow_tool_pins (workflow が入れる道具はすべて版を固定、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/workflow_tool_pins.py )
)

step "ci.yml / docs: changed_paths oracle (path filter の判定器と trigger lint の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_changed_paths.py )
)

step "ci.yml / docs: changed_paths sync (on.push に paths が無い、pull_request の paths と pattern file が一致、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/changed_paths.py sync )
)

step "ci.yml / docs: workflow_timeouts oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_workflow_timeouts.py )
)

step "ci.yml / docs: workflow_timeouts (全 workflow の全 job に timeout-minutes、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/workflow_timeouts.py )
)

step "ci.yml / docs: history_free_tests oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_history_free_tests.py )
)

step "ci.yml / docs: history_free_tests (試験が repo の履歴を読まない、走査 0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/history_free_tests.py )
)

step "ci.yml / docs: law_ambiguity_lint oracle (検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_law_ambiguity_lint.py )
)

step "ci.yml / docs: law_ambiguity_lint (method scope / range provenance / 言語中立性、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/law_ambiguity_lint.py laws/spike )
)

step "ci.yml / docs: law_rules oracle (規則の Law の読み・答え・corpus・被覆の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_law_rules.py )
)

step "ci.yml / docs: rule_law_ids oracle (規則の Law の識別子 v2 を独立実装で計算する検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/rule_law_ids.py --self-test )
)

step "ci.yml / docs: rule_law_ids (laws/ の規則の Law の識別子 v2 が tests/data の記録と一致、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/rule_law_ids.py --check )
)

step "ci.yml / docs: edition_check oracle (規則の集合の版の検査器自身の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_edition_check.py )
)

step "ci.yml / docs: edition_check (laws/<domain>/ の版の台帳・期間・凍結した例の再現・差分と changes の一致、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/edition_check.py --check )
)

step "ci.yml / docs: law_schema oracle (x-input の型の構文と照合の試験)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/test_law_schema.py )
)

step "ci.yml / docs: law_schema (laws/spike の全 x-input の型を読む、0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python scripts/law_schema.py laws/spike )
)

step "ci.yml / docs: probe checker (the kind of an implementation decides which probes count)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python conformance/test_check_probes.py )
)

step "ci.yml / docs: conformance runner (every spawned request receives the law directory)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python conformance/test_run_conformance.py )
)

step "ci.yml / docs: reference implementation (a non-finite value of a quantitative law is a rejection)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python conformance/test_ref_finite.py )
)

step "ci.yml / docs: probes (決めた読み方を参照実装で確かめる、比較 0 件は fail)"
(
  gh_step ci.yml.docs
( export CARGO_TERM_COLOR="always"; python conformance/check_probes.py --kind reader -- python conformance/ref_impl.py )
)

step "ci.yml / actionlint: actionlint"
(
  gh_step ci.yml.actionlint
actionlint .github/workflows/*.yml
)

step "security-audit.yml / deny: Run cargo deny check all"
(
  gh_step security-audit.yml.deny
( export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"; cargo deny --all-features check all )
)

step "security-audit.yml / unused-deps: Run cargo machete"
(
  gh_step security-audit.yml.unused-deps
( export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"; cargo machete )
)

step "security-audit.yml / stub-guard: Detect panic!(STUB) in src/** (blocking)"
(
  gh_step security-audit.yml.stub-guard
(
  export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"
  set -eo pipefail
  hits=$(grep -rnE 'panic!\([^)]*STUB' \
    . --include="*.rs" \
    --exclude-dir=bin \
    --exclude-dir=target \
    --exclude-dir=fuzz \
    || true)
  if [ -n "$hits" ]; then
    echo "❌ STUB panic detected in production path:"
    echo "$hits"
    exit 1
  fi
  echo "✓ No panic!(STUB) in workspace src/"
)
)

step "security-audit.yml / stub-guard: Detect todo! / unimplemented! (informational)"
(
  gh_step security-audit.yml.stub-guard
(
  export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"
  set -eo pipefail
  hits=$(grep -rnE 'todo!\(|unimplemented!\(' \
    . --include="*.rs" \
    --exclude-dir=bin \
    --exclude-dir=target \
    --exclude-dir=fuzz \
    || true)
  if [ -n "$hits" ]; then
    echo "::warning::todo!() / unimplemented!() found (legitimate fail-fast stub, informational, not blocking):"
    head -n 50 <<< "$hits"
  else
    echo "✓ No todo! / unimplemented! in workspace src/"
  fi
)
)

step "security-audit.yml / stub-guard: Detect dbg!() residual in src/**"
(
  gh_step security-audit.yml.stub-guard
(
  export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"
  set -eo pipefail
  hits=$(grep -rn 'dbg!(' . --include="*.rs" \
    --exclude-dir=target --exclude-dir=fuzz || true)
  if [ -n "$hits" ]; then
    echo "❌ dbg!() macro left in src/:"
    echo "$hits"
    exit 1
  fi
  echo "✓ No dbg!() in workspace"
)
)

step "security-audit.yml / stub-guard: Detect TODO / FIXME / XXX / HACK (informational)"
(
  gh_step security-audit.yml.stub-guard
(
  export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"
  set -eo pipefail
  hits=$(grep -rnE 'TODO|FIXME|XXX|HACK' . --include="*.rs" \
    --exclude-dir=target --exclude-dir=fuzz || true)
  if [ -n "$hits" ]; then
    echo "::warning::TODO/FIXME/XXX/HACK found (informational, not blocking):"
    head -n 50 <<< "$hits"
  else
    echo "✓ No TODO/FIXME/XXX/HACK in workspace"
  fi
)
)

step "fuzz.yml / fuzz: Build fuzz target [target=fuzz_lol_parse]"
(
  gh_step fuzz.yml.fuzz
if has_toolchain nightly && cargo +nightly fuzz --version >/dev/null 2>&1; then
  (
    export CARGO_TERM_COLOR="always"
    cd fuzz
    cargo +nightly fuzz build "fuzz_lol_parse"
  )
else
  echo 'PREFLIGHT-SKIP: fuzz.yml / fuzz: Build fuzz target [target=fuzz_lol_parse]: nightly / cargo-fuzz not installed' >&2
fi
)

step "fuzz.yml / fuzz: Build fuzz target [target=fuzz_lol_to_wgsl]"
(
  gh_step fuzz.yml.fuzz
if has_toolchain nightly && cargo +nightly fuzz --version >/dev/null 2>&1; then
  (
    export CARGO_TERM_COLOR="always"
    cd fuzz
    cargo +nightly fuzz build "fuzz_lol_to_wgsl"
  )
else
  echo 'PREFLIGHT-SKIP: fuzz.yml / fuzz: Build fuzz target [target=fuzz_lol_to_wgsl]: nightly / cargo-fuzz not installed' >&2
fi
)

step "fuzz.yml / fuzz: Build fuzz target [target=fuzz_lol_eval]"
(
  gh_step fuzz.yml.fuzz
if has_toolchain nightly && cargo +nightly fuzz --version >/dev/null 2>&1; then
  (
    export CARGO_TERM_COLOR="always"
    cd fuzz
    cargo +nightly fuzz build "fuzz_lol_eval"
  )
else
  echo 'PREFLIGHT-SKIP: fuzz.yml / fuzz: Build fuzz target [target=fuzz_lol_eval]: nightly / cargo-fuzz not installed' >&2
fi
)

step "fuzz.yml / fuzz: Build fuzz target [target=fuzz_lol_emit_parity]"
(
  gh_step fuzz.yml.fuzz
if has_toolchain nightly && cargo +nightly fuzz --version >/dev/null 2>&1; then
  (
    export CARGO_TERM_COLOR="always"
    cd fuzz
    cargo +nightly fuzz build "fuzz_lol_emit_parity"
  )
else
  echo 'PREFLIGHT-SKIP: fuzz.yml / fuzz: Build fuzz target [target=fuzz_lol_emit_parity]: nightly / cargo-fuzz not installed' >&2
fi
)

step "fuzz.yml / fuzz: Build fuzz target [target=fuzz_layout_decode]"
(
  gh_step fuzz.yml.fuzz
if has_toolchain nightly && cargo +nightly fuzz --version >/dev/null 2>&1; then
  (
    export CARGO_TERM_COLOR="always"
    cd fuzz
    cargo +nightly fuzz build "fuzz_layout_decode"
  )
else
  echo 'PREFLIGHT-SKIP: fuzz.yml / fuzz: Build fuzz target [target=fuzz_layout_decode]: nightly / cargo-fuzz not installed' >&2
fi
)

step "fuzz.yml / fuzz: Build fuzz target [target=fuzz_rule_law_read]"
(
  gh_step fuzz.yml.fuzz
if has_toolchain nightly && cargo +nightly fuzz --version >/dev/null 2>&1; then
  (
    export CARGO_TERM_COLOR="always"
    cd fuzz
    cargo +nightly fuzz build "fuzz_rule_law_read"
  )
else
  echo 'PREFLIGHT-SKIP: fuzz.yml / fuzz: Build fuzz target [target=fuzz_rule_law_read]: nightly / cargo-fuzz not installed' >&2
fi
)

step "fuzz.yml / fuzz: Build fuzz target [target=fuzz_world_law_read]"
(
  gh_step fuzz.yml.fuzz
if has_toolchain nightly && cargo +nightly fuzz --version >/dev/null 2>&1; then
  (
    export CARGO_TERM_COLOR="always"
    cd fuzz
    cargo +nightly fuzz build "fuzz_world_law_read"
  )
else
  echo 'PREFLIGHT-SKIP: fuzz.yml / fuzz: Build fuzz target [target=fuzz_world_law_read]: nightly / cargo-fuzz not installed' >&2
fi
)

step "conformance.yml / corpus: score the reference implementation (corpus + probes, kind reader)"
(
  gh_step conformance.yml.corpus
( export MIN_VECTORS="637" JOBS="4" PYTHON="python"; conformance/score.sh --kind reader python conformance/ref_impl.py )
)

step "conformance.yml / corpus: must-red controls"
(
  gh_step conformance.yml.corpus
( export MIN_VECTORS="637" JOBS="4" PYTHON="python"; conformance/controls.sh )
)

step "conformance.yml / rules: build the Rust reader of rule laws (with the call)"
(
  gh_step conformance.yml.rules
( cargo build -p alice-lol --example rule_conformance --features crypto-calls )
)

step "conformance.yml / rules: score it on the rule-law vectors of the corpus"
(
  gh_step conformance.yml.rules
( export PYTHON="python" JOBS="4"; conformance/score_rules.sh "${CARGO_TARGET_DIR:-target}"/debug/examples/rule_conformance )
)

step "conformance.yml / rules: score it on the money laws (laws/money-fixture, a currency table named by identifier)"
(
  gh_step conformance.yml.rules
( export PYTHON="python" LAWS="laws/money-fixture" JOBS="4"; conformance/score_rules.sh "${CARGO_TARGET_DIR:-target}"/debug/examples/rule_conformance )
)

step "eol.yml / eol: Line endings (tests, then check)"
(
  gh_step eol.yml.eol
(
  python scripts/test_check_eol.py
  python scripts/check_eol.py
)
)

step "g3-ir.yml / ir: Probe tests (each probe compiled for both architectures, expected verdicts) [target=x86_64-unknown-linux-gnu]"
(
  gh_step g3-ir.yml.ir
( export CARGO_TERM_COLOR="always"; python3 scripts/test_fneg_fma_ir_check.py )
)

step "grid-teeth-check.yml / changes: every mutant still applies (no build)"
(
  gh_step grid-teeth-check.yml.changes
(
  python3 scripts/test_grid_teeth_check.py
  bash scripts/grid_teeth_check.sh --anchors-only
)
)

step "grid-teeth-check.yml / grid-teeth-check: grid_teeth_check (M1-M5, each mutant must turn its target red)"
(
  gh_step grid-teeth-check.yml.grid-teeth-check
( bash scripts/grid_teeth_check.sh )
)

step "public-text.yml / public-text: Tests of scripts/public_text.sh (no network)"
(
  gh_step public-text.yml.public-text
( python scripts/test_public_text.py )
)

if preflight_paths paths '["alice-lol/src/law.rs", "alice-lol/src/audit_law.rs", "alice-lol/src/law_id.rs", "alice-lol/tests/analytic_law.rs", "alice-lol/tests/law_tests.rs", "alice-lol/tests/law_corpus_oracle.rs", "alice-lol/tests/audit_law_parity.rs", "alice-lol/tests/audit_law_semantics.rs", "alice-lol/tests/law_id_oracle.rs", ".cargo/mutants.toml", ".github/workflows/quality-deep.yml"]'; then
step "quality-deep.yml / mutants: Mutants (law cores, shard 0/4) [shard=0]"
(
  gh_step quality-deep.yml.mutants
(
  export CARGO_TERM_COLOR="always"
  # 変異した `const fn` が rustc の const-eval を無限ループさせ、
  # test timeout が効かないまま runner が OOM で死ぬ
  ulimit -v 6291456
  set +e
  # `--output DIR` は **DIR の中に mutants.out を作る** ので、指定すると
  # 結果は mutants.out/mutants.out/ に落ちる 既定 (workspace 直下の
  # mutants.out) に任せて、下の gate と path を一致させる
  # (2026-09-27 run 36325718354: gate が mutants.out/missed.txt を見て
  #  いたが実体は mutants.out/mutants.out/missed.txt にあり、生存変異
  #  22 件を抱えたまま 4 shard 全部が success = false green だった)
  cargo mutants --in-place --shard 0/4 \
    --timeout 300 --build-timeout 240 \
    --file alice-lol/src/law.rs \
    --file alice-lol/src/audit_law.rs \
    --file alice-lol/src/law_id.rs \
    --re 'probe_ball|probe_pair|gap_exceeds|contact_upper_bound|interval_sign|box_expand|box_children|box_nearest|thickness_verdict|pair_verdict|check_min_thickness|check_non_overlap|check_containment|check_contact|hard_verdict|is_proven|lipschitz_enclosure|refine_with_lipschitz|evaluate|check_evidence|check_ranges|check_expectations|sorted_values|version_key|passed|hex32|nibble|fold_semantics_pins|audit_verdict_order_fingerprint|length_prefixed|LawIdHasher::|AuditLaw::law_id' \
    -- --lib --test analytic_law --test law_tests --test audit_law_parity --test audit_law_semantics --test law_id_oracle
  rc=$?
  set -e
  # 0 = 全て caught、2 = missed あり、3 = timeout あり → ここでは測定結果
  # として受け、下の gate で中身を見る それ以外 (4 = baseline red 等) は
  # 「何も測れていない」ので即 fail
  case $rc in 0 | 2 | 3) ;; *) echo "::error::cargo-mutants exit $rc (baseline red or usage error)"; exit $rc ;; esac
)
)
else
  echo 'PREFLIGHT-SKIP: quality-deep.yml / mutants: Mutants (law cores, shard 0/4) [shard=0]: the change touches none of its push paths' >&2
fi

if preflight_paths paths '["alice-lol/src/law.rs", "alice-lol/src/audit_law.rs", "alice-lol/src/law_id.rs", "alice-lol/tests/analytic_law.rs", "alice-lol/tests/law_tests.rs", "alice-lol/tests/law_corpus_oracle.rs", "alice-lol/tests/audit_law_parity.rs", "alice-lol/tests/audit_law_semantics.rs", "alice-lol/tests/law_id_oracle.rs", ".cargo/mutants.toml", ".github/workflows/quality-deep.yml"]'; then
step "quality-deep.yml / mutants: Mutants (law cores, shard 1/4) [shard=1]"
(
  gh_step quality-deep.yml.mutants
(
  export CARGO_TERM_COLOR="always"
  # 変異した `const fn` が rustc の const-eval を無限ループさせ、
  # test timeout が効かないまま runner が OOM で死ぬ
  ulimit -v 6291456
  set +e
  # `--output DIR` は **DIR の中に mutants.out を作る** ので、指定すると
  # 結果は mutants.out/mutants.out/ に落ちる 既定 (workspace 直下の
  # mutants.out) に任せて、下の gate と path を一致させる
  # (2026-09-27 run 36325718354: gate が mutants.out/missed.txt を見て
  #  いたが実体は mutants.out/mutants.out/missed.txt にあり、生存変異
  #  22 件を抱えたまま 4 shard 全部が success = false green だった)
  cargo mutants --in-place --shard 1/4 \
    --timeout 300 --build-timeout 240 \
    --file alice-lol/src/law.rs \
    --file alice-lol/src/audit_law.rs \
    --file alice-lol/src/law_id.rs \
    --re 'probe_ball|probe_pair|gap_exceeds|contact_upper_bound|interval_sign|box_expand|box_children|box_nearest|thickness_verdict|pair_verdict|check_min_thickness|check_non_overlap|check_containment|check_contact|hard_verdict|is_proven|lipschitz_enclosure|refine_with_lipschitz|evaluate|check_evidence|check_ranges|check_expectations|sorted_values|version_key|passed|hex32|nibble|fold_semantics_pins|audit_verdict_order_fingerprint|length_prefixed|LawIdHasher::|AuditLaw::law_id' \
    -- --lib --test analytic_law --test law_tests --test audit_law_parity --test audit_law_semantics --test law_id_oracle
  rc=$?
  set -e
  # 0 = 全て caught、2 = missed あり、3 = timeout あり → ここでは測定結果
  # として受け、下の gate で中身を見る それ以外 (4 = baseline red 等) は
  # 「何も測れていない」ので即 fail
  case $rc in 0 | 2 | 3) ;; *) echo "::error::cargo-mutants exit $rc (baseline red or usage error)"; exit $rc ;; esac
)
)
else
  echo 'PREFLIGHT-SKIP: quality-deep.yml / mutants: Mutants (law cores, shard 1/4) [shard=1]: the change touches none of its push paths' >&2
fi

if preflight_paths paths '["alice-lol/src/law.rs", "alice-lol/src/audit_law.rs", "alice-lol/src/law_id.rs", "alice-lol/tests/analytic_law.rs", "alice-lol/tests/law_tests.rs", "alice-lol/tests/law_corpus_oracle.rs", "alice-lol/tests/audit_law_parity.rs", "alice-lol/tests/audit_law_semantics.rs", "alice-lol/tests/law_id_oracle.rs", ".cargo/mutants.toml", ".github/workflows/quality-deep.yml"]'; then
step "quality-deep.yml / mutants: Mutants (law cores, shard 2/4) [shard=2]"
(
  gh_step quality-deep.yml.mutants
(
  export CARGO_TERM_COLOR="always"
  # 変異した `const fn` が rustc の const-eval を無限ループさせ、
  # test timeout が効かないまま runner が OOM で死ぬ
  ulimit -v 6291456
  set +e
  # `--output DIR` は **DIR の中に mutants.out を作る** ので、指定すると
  # 結果は mutants.out/mutants.out/ に落ちる 既定 (workspace 直下の
  # mutants.out) に任せて、下の gate と path を一致させる
  # (2026-09-27 run 36325718354: gate が mutants.out/missed.txt を見て
  #  いたが実体は mutants.out/mutants.out/missed.txt にあり、生存変異
  #  22 件を抱えたまま 4 shard 全部が success = false green だった)
  cargo mutants --in-place --shard 2/4 \
    --timeout 300 --build-timeout 240 \
    --file alice-lol/src/law.rs \
    --file alice-lol/src/audit_law.rs \
    --file alice-lol/src/law_id.rs \
    --re 'probe_ball|probe_pair|gap_exceeds|contact_upper_bound|interval_sign|box_expand|box_children|box_nearest|thickness_verdict|pair_verdict|check_min_thickness|check_non_overlap|check_containment|check_contact|hard_verdict|is_proven|lipschitz_enclosure|refine_with_lipschitz|evaluate|check_evidence|check_ranges|check_expectations|sorted_values|version_key|passed|hex32|nibble|fold_semantics_pins|audit_verdict_order_fingerprint|length_prefixed|LawIdHasher::|AuditLaw::law_id' \
    -- --lib --test analytic_law --test law_tests --test audit_law_parity --test audit_law_semantics --test law_id_oracle
  rc=$?
  set -e
  # 0 = 全て caught、2 = missed あり、3 = timeout あり → ここでは測定結果
  # として受け、下の gate で中身を見る それ以外 (4 = baseline red 等) は
  # 「何も測れていない」ので即 fail
  case $rc in 0 | 2 | 3) ;; *) echo "::error::cargo-mutants exit $rc (baseline red or usage error)"; exit $rc ;; esac
)
)
else
  echo 'PREFLIGHT-SKIP: quality-deep.yml / mutants: Mutants (law cores, shard 2/4) [shard=2]: the change touches none of its push paths' >&2
fi

if preflight_paths paths '["alice-lol/src/law.rs", "alice-lol/src/audit_law.rs", "alice-lol/src/law_id.rs", "alice-lol/tests/analytic_law.rs", "alice-lol/tests/law_tests.rs", "alice-lol/tests/law_corpus_oracle.rs", "alice-lol/tests/audit_law_parity.rs", "alice-lol/tests/audit_law_semantics.rs", "alice-lol/tests/law_id_oracle.rs", ".cargo/mutants.toml", ".github/workflows/quality-deep.yml"]'; then
step "quality-deep.yml / mutants: Mutants (law cores, shard 3/4) [shard=3]"
(
  gh_step quality-deep.yml.mutants
(
  export CARGO_TERM_COLOR="always"
  # 変異した `const fn` が rustc の const-eval を無限ループさせ、
  # test timeout が効かないまま runner が OOM で死ぬ
  ulimit -v 6291456
  set +e
  # `--output DIR` は **DIR の中に mutants.out を作る** ので、指定すると
  # 結果は mutants.out/mutants.out/ に落ちる 既定 (workspace 直下の
  # mutants.out) に任せて、下の gate と path を一致させる
  # (2026-09-27 run 36325718354: gate が mutants.out/missed.txt を見て
  #  いたが実体は mutants.out/mutants.out/missed.txt にあり、生存変異
  #  22 件を抱えたまま 4 shard 全部が success = false green だった)
  cargo mutants --in-place --shard 3/4 \
    --timeout 300 --build-timeout 240 \
    --file alice-lol/src/law.rs \
    --file alice-lol/src/audit_law.rs \
    --file alice-lol/src/law_id.rs \
    --re 'probe_ball|probe_pair|gap_exceeds|contact_upper_bound|interval_sign|box_expand|box_children|box_nearest|thickness_verdict|pair_verdict|check_min_thickness|check_non_overlap|check_containment|check_contact|hard_verdict|is_proven|lipschitz_enclosure|refine_with_lipschitz|evaluate|check_evidence|check_ranges|check_expectations|sorted_values|version_key|passed|hex32|nibble|fold_semantics_pins|audit_verdict_order_fingerprint|length_prefixed|LawIdHasher::|AuditLaw::law_id' \
    -- --lib --test analytic_law --test law_tests --test audit_law_parity --test audit_law_semantics --test law_id_oracle
  rc=$?
  set -e
  # 0 = 全て caught、2 = missed あり、3 = timeout あり → ここでは測定結果
  # として受け、下の gate で中身を見る それ以外 (4 = baseline red 等) は
  # 「何も測れていない」ので即 fail
  case $rc in 0 | 2 | 3) ;; *) echo "::error::cargo-mutants exit $rc (baseline red or usage error)"; exit $rc ;; esac
)
)
else
  echo 'PREFLIGHT-SKIP: quality-deep.yml / mutants: Mutants (law cores, shard 3/4) [shard=3]: the change touches none of its push paths' >&2
fi

step "release-profile.yml / release: Law tests (release, default)"
(
  gh_step release-profile.yml.release
( export CARGO_TERM_COLOR="always"; scripts/law_tests.sh default --release )
)

step "release-profile.yml / release: Law tests (release, physics)"
(
  gh_step release-profile.yml.release
( export CARGO_TERM_COLOR="always"; scripts/law_tests.sh physics --release )
)

step "release-profile.yml / release: Stdlib wall oracle (release)"
(
  gh_step release-profile.yml.release
( export CARGO_TERM_COLOR="always"; scripts/cargo_test_nonzero.sh -p alice-lol --release --test analytic_stdlib_walls )
)

step "semver-checks.yml / semver-checks: semver gate (tests)"
(
  gh_step semver-checks.yml.semver-checks
( export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"; python3 scripts/test_semver_gate.py )
)

step "semver-checks.yml / semver-checks: release baseline (tests, the shared base of a crate under a publication freeze)"
(
  gh_step semver-checks.yml.semver-checks
( export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"; python3 scripts/test_release_baseline.py )
)

step "semver-checks.yml / semver-checks: semver gate (alice-lol, latest crates.io release, every consumer feature set)"
(
  gh_step semver-checks.yml.semver-checks
( export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"; python3 scripts/semver_gate.py --manifest alice-lol/Cargo.toml --config .github/semver-gate.toml --target-dir target/semver )
)

step "ci.yml / wiring-guard: ALICE-Law G11 self-check (the four G11 checks at the pinned revision)"
(
  rev=$(awk '$1 == "rev" { print $2 }' .github/shared-files-pin)
  law=$(mktemp -d)
  trap 'rm -rf "$law"' EXIT
  git -c core.autocrlf=false clone --quiet --filter=blob:none https://github.com/ext-sakamoro/ALICE-Law.git "$law/alice-law"
  git -C "$law/alice-law" checkout --quiet --detach "$rev"
  python3 "$law/alice-law/scripts/g11_self_check.py" --repo . --name ALICE-LOL
)

step "g3-ir.yml: no negated fma result in the release IR (this host's target)"
python3 scripts/fneg_fma_ir_check.py --package alice-lol --all-features --findings-only

step "public-text.yml: public text (ALICE-Law checker at the pin; tree, then the commits)"
scripts/public_text.sh

step "ci.yml / registry-consumer: path dependencies classify (package_integrity --patches, no build)"
python3 scripts/package_integrity.py --member alice-lol --patches > /dev/null

if [[ $quick -eq 1 ]]; then
  echo; echo "preflight --quick OK (test / bench suites skipped)"; exit 0
fi

step "ci.yml / test: Test"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test  2>&1 | tee "$RUNNER_TEMP/cargo-test.log" )
)

step "ci.yml / test: Test (roblox oracle, named)"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test  --test analytic_roblox_export )
)

step "ci.yml / test: Test [features=--features llm-bridge]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test --features llm-bridge 2>&1 | tee "$RUNNER_TEMP/cargo-test.log" )
)

step "ci.yml / test: Test (roblox oracle, named) [features=--features llm-bridge]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test --features llm-bridge --test analytic_roblox_export )
)

step "ci.yml / test: Test [features=--features glsl,wgsl,hlsl]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test --features glsl,wgsl,hlsl 2>&1 | tee "$RUNNER_TEMP/cargo-test.log" )
)

step "ci.yml / test: Test (roblox oracle, named) [features=--features glsl,wgsl,hlsl]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test --features glsl,wgsl,hlsl --test analytic_roblox_export )
)

step "ci.yml / test: Test [features=--features physics]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test --features physics 2>&1 | tee "$RUNNER_TEMP/cargo-test.log" )
)

step "ci.yml / test: Test (roblox oracle, named) [features=--features physics]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test --features physics --test analytic_roblox_export )
)

step "ci.yml / test: Test [features=--features roblox]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test --features roblox 2>&1 | tee "$RUNNER_TEMP/cargo-test.log" )
)

step "ci.yml / test: Test (roblox oracle, named) [features=--features roblox]"
(
  gh_step ci.yml.test
( export CARGO_TERM_COLOR="always"; cargo test --features roblox --test analytic_roblox_export )
)

step "ci.yml / geometry-digest: Geometry identifier and digest oracles"
(
  gh_step ci.yml.geometry-digest
(
  export CARGO_TERM_COLOR="never"
  set -euo pipefail
  scripts/cargo_test_nonzero.sh -p alice-lol --lib geometry_id
  scripts/cargo_test_nonzero.sh -p alice-lol --lib quat_from_euler_xyz_is_bit_identical_across_architectures
  scripts/cargo_test_nonzero.sh -p alice-lol --lib y_component_cancellation_preserves_a_negative_zero_input
  scripts/run_tests.sh geometry_id_oracle=4,stdlib_profile_determinism_oracle,laser_pattern_digest_golden,golden_compare=9,motion_frame_oracle=6 -- \
    cargo test -p alice-lol --test geometry_id_oracle --test stdlib_profile_determinism_oracle \
    --test laser_pattern_digest_golden --test golden_compare --test motion_frame_oracle
)
)

step "ci.yml / geometry-digest: Float environment (G14)"
(
  gh_step ci.yml.geometry-digest
( export CARGO_TERM_COLOR="never"; scripts/run_tests.sh float_environment=2 -- cargo test -p alice-lol --test float_environment )
)

step "ci.yml / geometry-digest: Geometry identifier and digest oracles [profile= --release]"
(
  gh_step ci.yml.geometry-digest
(
  export CARGO_TERM_COLOR="never"
  set -euo pipefail
  scripts/cargo_test_nonzero.sh -p alice-lol --release --lib geometry_id
  scripts/cargo_test_nonzero.sh -p alice-lol --release --lib quat_from_euler_xyz_is_bit_identical_across_architectures
  scripts/cargo_test_nonzero.sh -p alice-lol --release --lib y_component_cancellation_preserves_a_negative_zero_input
  scripts/run_tests.sh geometry_id_oracle=4,stdlib_profile_determinism_oracle,laser_pattern_digest_golden,golden_compare=9,motion_frame_oracle=6 -- \
    cargo test -p alice-lol --release --test geometry_id_oracle --test stdlib_profile_determinism_oracle \
    --test laser_pattern_digest_golden --test golden_compare --test motion_frame_oracle
)
)

step "ci.yml / geometry-digest: Float environment (G14) [profile= --release]"
(
  gh_step ci.yml.geometry-digest
( export CARGO_TERM_COLOR="never"; scripts/run_tests.sh float_environment=2 -- cargo test -p alice-lol --release --test float_environment )
)

step "ci.yml / registry-consumer: registry consumer (macro の全 keyword を crates.io の依存で compile)"
(
  gh_step ci.yml.registry-consumer
( export CARGO_TERM_COLOR="always"; scripts/registry_consumer.sh )
)

step "ci.yml / gpu-parity: GPU ↔ CPU parity (grammar corpus + fixtures)"
(
  gh_step ci.yml.gpu-parity
( export CARGO_TERM_COLOR="always" ALICE_SDF_REQUIRE_GPU="1" WGPU_BACKEND="vulkan"; cargo test -p alice-lol --features wgsl --test gpu_parity -- --nocapture )
)

step "ci.yml / degenerate-grid: Degenerate-parameter grid (one-at-a-time / all-same / pairwise, ~35,000 cases)"
(
  gh_step ci.yml.degenerate-grid
( export CARGO_TERM_COLOR="always"; cargo test --test degenerate_grid -- --ignored --nocapture )
)

step "ci.yml / wiring-guard: fma-guard oracle (syn AST、検査器自身の試験)"
(
  gh_step ci.yml.wiring-guard
( export CARGO_TERM_COLOR="always"; cargo test --quiet --locked --manifest-path tools/no-outer-fneg-of-fma/Cargo.toml )
)

step "security-audit.yml / audit: Run cargo audit"
(
  gh_step security-audit.yml.audit
( export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"; cargo audit --deny yanked --ignore RUSTSEC-2025-0141 --ignore RUSTSEC-2024-0436 )
)

step "security-audit.yml / coverage: Run coverage"
(
  gh_step security-audit.yml.coverage
(
  log="$(mktemp)"
  set +e
  {
    ( export CARGO_TERM_COLOR="always" CARGO_NET_RETRY="5" CARGO_HTTP_MULTIPLEXING="false"; cargo llvm-cov --workspace --lib --summary-only 2>&1 )
  } 2>&1 | tee "${log}"
  rc=${PIPESTATUS[0]}
  n=$(sed $'s/\033\[[0-9;]*m//g' "${log}" | awk '$1 == "TOTAL" && $2 ~ /^[0-9]+$/ && $3 ~ /^[0-9]+$/ {n = $2 - $3} END {print n + 0}')
  rm -f "${log}"
  set -e
  if [ -z "${n}" ] || [ "${n}" -eq 0 ]; then echo 'security-audit.yml / coverage: Run coverage: cargo-llvm-cov compared nothing (continue-on-error in CI; a run with no count fails)' >&2; exit 1; fi
  echo 'PREFLIGHT-INFO: security-audit.yml / coverage: Run coverage: continue-on-error in CI, '"exit ${rc}, ${n} compared" >&2
)
)

# CI runs that this run does not: named and counted in the receipt (run-preflight)
not_run() { echo "PREFLIGHT-NOT-RUN: $*"; }
# an OS leg runs here only when the host is of its family (ubuntu on Linux, macos on macOS)
leg_not_run() {
  case "$2:$(uname -s)" in
    ubuntu*:Linux|macos*:Darwin) ;;
    *) not_run "$1 [runs-on=$2] (an OS leg this host does not run)" ;;
  esac
}
not_run 'ci.yml:frame-targets:Add the wasm32 and iOS simulator targets (no cargo / grep)'
not_run 'ci.yml:clippy:Identifier moves (the release'"'"'s sibling checkouts) (needs network / runner-only)'
not_run 'ci.yml:wiring-guard: uses actions/setup-python@v6 (an action this file cannot run)'
not_run 'ci.yml:wiring-guard:ALICE-Law G11 self-check (the four G11 checks at the pinned revision) (no cargo / grep)'
not_run 'ci.yml:docs: uses actions/setup-python@v6 (an action this file cannot run)'
not_run 'ci.yml:docs:conformance requirements (mpmath) (no cargo / grep)'
not_run 'fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_lol_parse] (runner-only (open-ended or unprovable-bounded fuzz run))'
not_run 'fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_lol_parse] (its `if:` runs on what happened earlier on the runner)'
not_run 'fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_lol_to_wgsl] (runner-only (open-ended or unprovable-bounded fuzz run))'
not_run 'fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_lol_to_wgsl] (its `if:` runs on what happened earlier on the runner)'
not_run 'fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_lol_eval] (runner-only (open-ended or unprovable-bounded fuzz run))'
not_run 'fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_lol_eval] (its `if:` runs on what happened earlier on the runner)'
not_run 'fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_lol_emit_parity] (runner-only (open-ended or unprovable-bounded fuzz run))'
not_run 'fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_lol_emit_parity] (its `if:` runs on what happened earlier on the runner)'
not_run 'fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_layout_decode] (runner-only (open-ended or unprovable-bounded fuzz run))'
not_run 'fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_layout_decode] (its `if:` runs on what happened earlier on the runner)'
not_run 'fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_rule_law_read] (runner-only (open-ended or unprovable-bounded fuzz run))'
not_run 'fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_rule_law_read] (its `if:` runs on what happened earlier on the runner)'
not_run 'fuzz.yml:fuzz:Run fuzz target (time-boxed) [target=fuzz_world_law_read] (runner-only (open-ended or unprovable-bounded fuzz run))'
not_run 'fuzz.yml:fuzz:Check the runs (crash or 0 runs = fail) [target=fuzz_world_law_read] (its `if:` runs on what happened earlier on the runner)'
not_run 'conformance.yml:corpus: uses actions/setup-python@v6 (an action this file cannot run)'
not_run 'conformance.yml:corpus:conformance requirements (mpmath, pinned) (no cargo / grep)'
not_run 'conformance.yml:rules: uses actions/setup-python@v6 (an action this file cannot run)'
not_run 'conformance.yml:rules:conformance requirements (mpmath, pinned) (no cargo / grep)'
not_run 'eol.yml:eol: uses actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97 (an action this file cannot run)'
not_run 'g3-ir.yml:ir:Targets for the pinned toolchain [target=x86_64-unknown-linux-gnu] (no cargo / grep)'
not_run 'g3-ir.yml:ir:No negated fma result in alice-lol'"'"'s release IR [target=x86_64-unknown-linux-gnu] (its `if:` runs on what happened earlier on the runner)'
not_run 'g3-ir.yml:ir:Targets for the pinned toolchain [target=aarch64-unknown-linux-gnu] (no cargo / grep)'
not_run 'g3-ir.yml:ir:No negated fma result in alice-lol'"'"'s release IR [target=aarch64-unknown-linux-gnu] (its `if:` runs on what happened earlier on the runner)'
not_run 'law-readme-block.yml:check:ALICE-Law at the pinned revision (needs network / runner-only)'
not_run 'law-readme-block.yml:check:Check the block (no cargo / grep)'
not_run 'public-text.yml:public-text: uses actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97 (an action this file cannot run)'
not_run 'public-text.yml:public-text:Public text (tree at HEAD, then the pushed commits) (reads BEFORE, PR_BASE, a value only the runner has)'
not_run 'quality-deep.yml:mutants:Summary + gate (missed must be 0) [shard=0] (needs network / runner-only)'
not_run 'quality-deep.yml:mutants:Summary + gate (missed must be 0) [shard=1] (needs network / runner-only)'
not_run 'quality-deep.yml:mutants:Summary + gate (missed must be 0) [shard=2] (needs network / runner-only)'
not_run 'quality-deep.yml:mutants:Summary + gate (missed must be 0) [shard=3] (needs network / runner-only)'
not_run 'semver-checks.yml:semver-checks:Rust toolchain (rust-toolchain.toml) (no cargo / grep)'
not_run 'ui-collector.yml:collector: uses actions/setup-node@a0853c24544627f65ddf259abe73b1d18a591444 (an action this file cannot run)'
not_run 'ui-collector.yml:collector:Playwright and its headless Chromium (outside the repository) (no cargo / grep)'
not_run 'ui-collector.yml:collector:collect.test.mjs (fewer than MIN_TESTS passing fails) (needs network / runner-only)'
leg_not_run ci.yml:test macos-latest
leg_not_run ci.yml:test ubuntu-latest
leg_not_run ci.yml:geometry-digest ubuntu-latest
leg_not_run ci.yml:geometry-digest windows-latest
leg_not_run ci.yml:geometry-digest macos-latest
leg_not_run ci.yml:wiring-guard ubuntu-latest
leg_not_run ci.yml:wiring-guard macos-latest
leg_not_run ci.yml:wiring-guard windows-latest
leg_not_run ci.yml:docs ubuntu-latest
leg_not_run ci.yml:docs macos-latest
leg_not_run ci.yml:docs windows-latest
leg_not_run eol.yml:eol ubuntu-latest
leg_not_run eol.yml:eol macos-latest
leg_not_run eol.yml:eol windows-latest
leg_not_run g3-ir.yml:ir ubuntu-latest
leg_not_run g3-ir.yml:ir ubuntu-24.04-arm

echo; echo "preflight OK"
