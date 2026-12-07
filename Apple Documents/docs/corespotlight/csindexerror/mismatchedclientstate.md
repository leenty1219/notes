---
title: "mismatchedClientState"
path: /documentation/corespotlight/csindexerror/mismatchedclientstate
url: https://developer.apple.com/documentation/corespotlight/csindexerror/mismatchedclientstate
kind: property
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# mismatchedClientState

*Type Property*

The provided client state did not match the information in the index.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
static var mismatchedClientState: CSIndexError.Code { get }
```

## See Also

### Getting the error codes

- [`indexUnavailableError`](indexunavailableerror.md) — The indexer is unavailable.
- [`indexingUnsupported`](indexingunsupported.md) — Indexing isn’t supported on the device.
- [`invalidClientStateError`](invalidclientstateerror.md) — The provided client state data is invalid.
- [`invalidItemError`](invaliditemerror.md) — The searchable item object is invalid.
- [`quotaExceeded`](quotaexceeded.md) — The quota for the bundle has been exceeded.
- [`remoteConnectionError`](remoteconnectionerror.md) — An error occurred while communicating with the remote process.
- [`unknownError`](unknownerror.md) — An unknown error occurred.
