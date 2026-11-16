# Compatibility and refresh

Current SDK: **0.1.0-dev.4**. The accepted source profile remains unchanged. All 43 instruction argument/account declarations and referenced types are now checked against immutable Rust snapshots, with the lev handler's dynamic admin requirements applied explicitly. All source-defined vault accounts have local codecs, including the three omitted IDL entries. Source-derived extensions do not rewrite the accepted IDL or establish its generation provenance. Earlier milestone-specific statements below are retained as history and superseded where noted.

Current full binding and native transaction details are in BINDINGS.md. All 61 milestone 3 immutable files remain byte-identical. New source snapshots are copied unchanged and hash-checked. Cargo adds 16 locked registry packages for native message/lookup support; previously locked registry versions and the npm dependency graph are unchanged. The current full CI gate passes locally; the GitHub workflow is configured, not remotely run.

## Accepted development sources

| Source | Revision | Version |
| --- | --- | --- |
| lev | 2c70883ac805f02844530cab5989a98f769ef73e | program/evaluator 0.1.0; ENGINE_VERSION 1 |
| vault | 4ca958c7b958a3de2e07cc9060cf3a4a93060396 | program 0.1.0 |
| shared interfaces | 3b0580c47979387e03f11c280d93a5870c66cd3e | 0.5.0 |

The initial lev checkout is `main`, 15 commits ahead of origin/main, with six untracked `.DS_Store` files; tracked files are clean. Vault and shared interfaces are clean on main. Local committed lev work is deliberately the source of truth, not the older remote head. The manifest records actual source revisions and fingerprints, not assumed release tags. Contract repositories have only been read.

During this implementation lev advanced from the initially inspected d44feab6806cf89f4a1ce5005d6399553c65ec78 to 2c70883ac805f02844530cab5989a98f769ef73e (18 commits ahead of origin/main). The drift checker failed as intended. The three commits change only handover/audit/STATE.md, handover/design-decisions.md and the new handover/news-spread-design.md. Those differences were reviewed: decision 73 is PROPOSED, with no implementation. All protocol source, selected IDL and fixture bytes remain unchanged. The manifest retains this inspection history; no proposed news rules were implemented. The narrowly constrained `refresh-reviewed-docs` maintainer command records this reviewed documentation update without replacing source vectors; it rejects any other path/code drift.

Available IDLs were inspected without running any contract generator. Lev IDL SHA-256: `f11690ed39dd083e3a90116c71f8b102877529f1b97dfe82c5d03b560fbfbba8`. Vault IDL SHA-256: `27c7f430553713d96b3e96333e562a2691615f769781bfdf5311b189d782b111`.

Both IDL instruction-name sets, declared program addresses, and default Anchor instruction/account/event discriminators match the inspected source conventions. This is a partial freshness check, not proof that every argument, account layout, or IDL field was generated from that revision. The implemented cancel_pass path additionally checks the source's account declarations, writable/trader signer flags, PDA seed constant, no-argument entry point, event fields, and matching Anchor 0.32.2 CPI expansion. Immutable Anchor source snippets are included as evidence; the SDK builds neither Anchor nor the contract programs.

## Upstream handover requirements

1. **Complete versioned account exports / IDL.** Vault's available IDL includes only ProductRegistry, TraderState and VaultState. Source also declares PayoutClaim, BondPosition and BondCapTracker in the corresponding state files. Milestone 4 implements those three layouts from complete checked Rust declarations and independent synthetic records, including canonical discriminator/address/bump checks. They are usable local source bindings. Claude should still provide final exported layouts/vectors or a complete IDL and generation provenance for handover; the current omission no longer blocks an SDK account reader.
2. **Deployment attestations.** Final program IDs, cluster/genesis identity, exact source commits/features, build/tool versions, binary hashes, and independently checked deployed code are still needed before a deployed compatibility profile can be accepted. Lev explicitly identifies its current declared ID as a placeholder in its lib.rs preamble. No current deployed-compatibility claim is made for either program.
3. **Generated artifact provenance.** A reproducible generation recipe and source revision/build manifest for final IDLs remain required. Current artifacts are recorded as unverified generation provenance; never regenerate them in the read-only repositories from this chat.
4. **Canonical crate distribution.** The source exports evaluator::codec, evaluator::compute and journal-types codecs. The SDK now vendors the complete unchanged journal-types 0.1.0 crate and its original tests, alongside the original order codec. Its source hashes are pinned to the accepted lev revision and included in source archives. The engine/evaluator runtime is not copied. A direct adapter accepting evaluator::Batch still needs an agreed immutable evaluator crate distribution; current plans accept its encoded batch, kind, ascending markets, cu_limit and tx_format explicitly.

## Decisions affecting consumers

- Trading intents are raw wallet-signed off-chain messages. Lifecycle instructions are unsigned Solana instructions to include in separately authorized transactions. Their authority flows are distinct.
- The compatibility inventory's account flags are **IDL declarations**, not a complete signer policy. Lev uses UncheckedAccount for admin_a/admin_b and checks `.is_signer` in handlers (`instructions/admin_action.rs:38`). Both admins are required for most operations, either for create/update market, and pause/unpause have different requirements (`instructions/set_paused.rs:7`). Future admin builders must explicitly set appropriate signer flags. The current trader path has no such discrepancy.
- `hold_account` and `touch_activity` require the evaluator; `release_account` requires the trader; `finalize_pass` allows any rent payer. Inventory records these source-confirmed categories.
- `PayoutOutcome::Paid` means accepted and queued. Settlement is through the existing keeper/heartbeat and can be partial. Do not expose it as tokens transferred.
- Every journal batch must consume the canonical evaluator's `Batch.cu_limit` and `Batch.tx_format`, including explicit compute budget and version-0 lookup support when required. `crates/evaluator/src/lib.rs` still contains a historical 200,000-CU summary; the exported compute module and newer backend-compute-contract.md supersede it. Milestone 3 exports Rust/TS instruction plans and TypeScript compiled messages using those supplied values; it does not recreate recommended_cu_limit or choose a format.
- The current source launch configuration has 21 markets and evolving spread work; no SDK catalogue, cost schedule or proposed news rule is introduced. Configuration hashes detect changes without copying numbers into a second authority.

## Refresh procedure

1. Run `tools/evidence.py check` with the three explicit source roots. A changed revision, selected file, added relevant file, or missing file fails. New SDK work must begin by reviewing the drift, not rebaselining a failing test.
2. In a separate SDK candidate directory, inspect applicable instructions and Git state; review source changes, handover notes, authorities, numeric semantics, discriminator/argument/account changes, IDL completeness, proof limits and compute-model exports. Do not run contract builds or generators.
3. Use `tools/evidence.py snapshot` only in a candidate without an accepted manifest. The script refuses to overwrite an existing manifest. Snapshot generation currently reads the cached Anchor 0.32.2 source matching this lev revision; a future Anchor change requires reviewing the generator checks as well.
4. Review changes to manifest, inventory, fixtures, source snapshots and generated definitions together. Retain original source-vector bytes. Extend the complete-path source checks before enabling another instruction. Semantic changes also require compatibility version review even if wire bytes do not change.
5. Run `npm ci --ignore-scripts` and `npm run check`. Review all resulting diffs. Update docs/STATUS.md, upstream blockers and consumer-facing changes. Keep `publish = false` / `private: true` until publication is explicitly authorized.
6. For a deployed profile, verify the final handover and chain evidence independently. Introduce the profile deliberately; do not allow a localnet configuration to imply devnet or mainnet compatibility.

## Versioning and reproducible source artifacts

Milestone 3 is **0.1.0-dev.3**, still the same source protocol profile. The npm dependency graph is unchanged. Cargo adds the local canonical journal-types crate and 25 locked registry packages for its unchanged property-test suite; existing registry package versions remain unchanged. The root workspace includes the canonical crate so its 80 upstream tests run in the normal gate. Format/clippy checks target the SDK package specifically to preserve all vendored source bytes.

VaultState's PDA includes admin keys that differ between the default build and the localnet feature build (`constants/admin.rs`). A localnet cluster label does not prove which features produced its binary. Therefore vault singleton/pool derivation, decoding and purchase/reset inputs require an explicit `default`/`localnet` build profile, pinned to both public-key pairs from that source. No private keys are read. Neither profile attests a deployment.

TypeScript lookup inputs include account address, owner, raw bytes and observation slot. Compilation rejects inactive tables and tables observed at or before their last extension slot, even when earlier entries might be usable; this is an intentionally conservative supported subset. Ownership/metadata checks are structural checks on caller-supplied data. Independently verify RPC and lookup contents before signing. Unsigned packet measurement reserves every signature slot and includes both budget instructions when a priority fee is present.

The following milestone 2 notes describe the prior increment and are retained for history.

Milestone 2 is **0.1.0-dev.2** with the same interface ID and source revisions. It adds account readers, three lifecycle builders, two events, PDA helpers and the release budget plan. The dependency graphs are unchanged. Original immutable fixtures remain byte-identical; seven additional unchanged source files and clearly marked synthetic lifecycle fixtures extend the evidence. `tools/lifecycle_evidence.py check` compares every new layout/flag/seed/compute requirement to its pinned source, checks generated readers, and includes version consistency checks. `tools/lifecycle_evidence.py generate` refreshes only the generated lifecycle bindings after review; `tools/lifecycle_vectors.py check` independently reproduces the synthetic byte records.

The fixed 400,000-CU limit for release_account comes from rule 3 of the pinned handover/backend-compute-contract.md (not the historical default or a copied batch table). A future exported lifecycle budget lookup would remove this document-level integration dependency. Journal construction must still consume evaluator Batch.cu_limit and Batch.tx_format; this milestone does not build journal transactions. Source/IDL layout checks found no need to change a contract or canonical implementation.

Version 0.1.0-dev.1 identifies a development milestone, not a release of all inventoried interfaces. Below 1.0, increment MINOR for breaking wire, authority, numeric-semantic or public API changes; PATCH for compatible fixes. Increment the development suffix for candidate revisions. Also change the interface ID when the accepted protocol profile changes incompatibly. Record exact SDK commit identity in consuming applications once commits are authorized. No SDK commit or remote was created in milestone 1.

Use locked builds; direct dependencies and host tool versions are pinned. Production builds must fetch an immutable SDK commit or reviewed source archive in CI, never use an absolute laptop path. The committed source tree and lockfiles suffice; optional upstream-drift checks are for maintainers only.

`python3 tools/release.py --output work/release` creates a deterministic source tar.gz plus SHA256SUMS and release-manifest.json. It fixes archive order, timestamps, owner/group and modes, includes the codec and fixtures, and excludes Git state, dependencies, generated dist, graph output and scratch work. Repeating against the same source produces the same bytes. Extract it, install with the lockfiles, then run `npm run check`. This is a **source-workspace artifact**, not a published Cargo/npm package or a guarantee of bit-identical compiled binaries across machines. Binary/toolchain reproducibility and registry packaging are subsequent release gates. The script performs no publish, push, signing or deployment.
