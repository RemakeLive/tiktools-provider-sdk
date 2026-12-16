# TikTools LIVE provider SDK

Build standalone executables for TikTools. The host starts one process per request and verifies its manifest, protocol and package integrity. Protocol v1 uses length-prefixed JSON over stdin/stdout. Reserve stdout for frames and send diagnostics to stderr.

- `tiktools-provider-sdk` provides the async entry point and session lifecycle.
- `tiktools-provider-api` defines the wire types and frame limits.
- `tiktools-live` defines platform-neutral events, channels and sessions.

## Implement a provider

Depend on `tiktools-provider-sdk` from this Git repository, pinned to a commit, and Tokio with macros and runtime support. Call `serve` with the same ID as your provider.json. For live.ingest, pass the request to `session.subscribe(request, handler)`. The handler receives the output session, host stream ID and requested channel. Send SessionStart before events, preserve the stream and requested channel ID, and declare only capabilities in the manifest. The SDK cancels the handler on host EOF. Keep credentials out of errors.

See [Twitch](https://github.com/RemakeLive/tiktools-provider-twitch) for subscriptions and [TikTok](https://github.com/RemakeLive/tiktools-provider-tiktok) for connection and discovery commands. Providers may implement different capabilities using the same protocol.

Run `cargo test --workspace --locked`. Test local packages with `tiktools provider link <directory>` using a directory containing provider.json and the compiled binary.
