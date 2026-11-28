# Release archives

The [release workflow](../.github/workflows/vscode-extension.yml) builds the six native CLI/VSIX
targets, the universal VSIX, and the shared npm packages. Its reusable packaging workflow also
tests the shared WASM runtime and installed extension hosts.

Run **Native packages and VS Code extension** with both publication inputs disabled to build,
verify, and attest archives without publishing them. Version tags and explicitly enabled
publication inputs use the same verified artifacts. Open VSX requires the repository's
`OVSX_PAT`; npm publishing uses its configured trusted publisher and retains `--provenance`.

The release job checks the complete inventory of fourteen npm archives and seven VSIX files,
verifies the VSIX SHA-256 sidecars, and creates `SHA256SUMS` for all archives. A pinned
`actions/attest` step generates Sigstore build-provenance attestations for the archives and the
checksum manifest. The `linguini-provenance` artifact contains that manifest and
`provenance.sigstore.json`. Both publishing jobs verify the manifest's signature, workflow
identity, source commit, and archive hashes before publishing anything.

To verify downloaded artifacts, place the archives, checksum manifest, and provenance bundle
from the same workflow run in one directory. Set `RELEASE_COMMIT` to the full commit SHA shown
by that run, then run:

```sh
gh attestation verify SHA256SUMS \
  --bundle provenance.sigstore.json \
  --repo antepodeum/Linguini \
  --signer-workflow antepodeum/Linguini/.github/workflows/vscode-extension.yml \
  --source-digest "$RELEASE_COMMIT" \
  --deny-self-hosted-runners &&
sha256sum -c SHA256SUMS
```

On macOS, use `shasum -a 256 -c SHA256SUMS` for the checksum command. Individual archives are
also attestation subjects: replace `SHA256SUMS` in the `gh` command with the downloaded archive
name to verify just that file. See [GitHub's attestation verification reference](https://cli.github.com/manual/gh_attestation_verify)
for the supported identity and bundle options.
