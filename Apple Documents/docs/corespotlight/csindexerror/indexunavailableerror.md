---
title: "indexUnavailableError"
path: /documentation/corespotlight/csindexerror/indexunavailableerror
url: https://developer.apple.com/documentation/corespotlight/csindexerror/indexunavailableerror
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# indexUnavailableError

*Type Property*

The indexer is unavailable.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
static var indexUnavailableError: CSIndexError.Code { get }
```

## See Also

### Getting the error codes

- [`indexingUnsupported`](indexingunsupported.md) — Indexing isn’t supported on the device.
- [`invalidClientStateError`](invalidclientstateerror.md) — The provided client state data is invalid.
- [`invalidItemError`](invaliditemerror.md) — The searchable item object is invalid.
- [`mismatchedClientState`](mismatchedclientstate.md) — The provided client state did not match the information in the index.
- [`quotaExceeded`](quotaexceeded.md) — The quota for the bundle has been exceeded.
- [`remoteConnectionError`](remoteconnectionerror.md) — An error occurred while communicating with the remote process.
- [`unknownError`](unknownerror.md) — An unknown error occurred.
