#!/bin/bash
# Everything a change has to pass, in Docker: the tests, the Widevine host against a stand-in for LG's library, and the
# build for the TV (left in build/app).
set -uo pipefail
cd "$(dirname "$0")/../.."
quiet() { grep -vE '^ *(Compiling|Downloaded|Downloading|Fresh|Locking|Updating) |\.\.\. ok$'; }
failed=0
for step in "cargo test --workspace" "./tools/test-fake-cdm.sh" "./tools/build.sh"; do
	echo "== $step"
	./tools/docker/run.sh $step 2>&1 | quiet || true
	[ "${PIPESTATUS[0]}" = 0 ] || { echo "FAILED: $step"; failed=1; }
done
exit $failed
