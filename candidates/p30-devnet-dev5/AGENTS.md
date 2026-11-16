# Setl8 SDK

Only this SDK workspace is writable. Contract repositories are read-only evidence: do not edit, build, format, deploy, commit, or run generators in them.

Read compatibility/manifest.json and docs/STATUS.md before continuing work. Fixtures and the vendored codec are upstream snapshots; never patch them to make a test pass. Review upstream changes as a new candidate snapshot and bump the interface/version when necessary.

Run npm run check for the SDK gate. Run the optional tools/evidence.py check with explicit upstream paths to detect source drift; it only reads those folders. Use locked dependency installs and builds. Keep production keys, RPC credentials, operations configuration, trading rules and evaluator decisions outside this library.

No remote repository, commits, push, package publication or deployment without the user's explicit authorization. Git identity for any authorized future commits is Rovik <therovikdev@gmail.com>; no attribution trailers.

If graphify-out/graph.json exists, query it before broad code searches. After source changes, run graphify update . in this SDK only. Graph maintenance must remain AST-only with no semantic API calls.
