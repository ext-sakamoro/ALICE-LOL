# Checks the generator cannot derive from the workflows, spliced into scripts/preflight.sh by its generator.
# The G11 self-check, the release IR check and the public text check are workflow steps the generator lists
# as not runnable here (runner paths, runner-only values); the path classification is the no-build half of
# the dispatch-only registry-consumer job, so a quick run sees a dependency path that job would refuse.

# @quick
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
