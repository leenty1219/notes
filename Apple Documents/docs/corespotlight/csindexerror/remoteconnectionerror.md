---
title: "remoteConnectionError"
path: /documentation/corespotlight/csindexerror/remoteconnectionerror
url: https://developer.apple.com/documentation/corespotlight/csindexerror/remoteconnectionerror
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# remoteConnectionError

*Type Property*

An error occurred while communicating with the remote process.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
static var remoteConnectionError: CSIndexError.Code { get }
```

## See Also

### Getting the error codes

- [`indexUnavailableError`](indexunavailableerror.md) — The indexer is unavailable.
- [`indexingUnsupported`](indexingunsupported.md) — Indexing isn’t supported on the device.
- [`invalidClientStateError`](invalidclientstateerror.md) — The provided client state data is invalid.
- [`invalidItemError`](invaliditemerror.md) — The searchable item object is invalid.
- [`mismatchedClientState`](mismatchedclientstate.md) — The provided client state did not match the information in the index.
- [`quotaExceeded`](quotaexceeded.md) — The quota for the bundle has been exceeded.
- [`unknownError`](unknownerror.md) — An unknown error occurred.
