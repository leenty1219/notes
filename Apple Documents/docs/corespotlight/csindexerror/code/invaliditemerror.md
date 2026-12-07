---
title: "CSIndexError.Code.invalidItemError"
path: /documentation/corespotlight/csindexerror/code/invaliditemerror
url: https://developer.apple.com/documentation/corespotlight/csindexerror/code/invaliditemerror
kind: case
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSIndexError.Code.invalidItemError

*Case*

The searchable item object is invalid.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
case invalidItemError
```

## Discussion

Verify the information in your [`CSSearchableItem`](../../cssearchableitem.md) object is correct.

## See Also

### Getting the indexing error codes

- [`CSIndexError.Code.indexUnavailableError`](indexunavailableerror.md) — The indexer is unavailable.
- [`CSIndexError.Code.indexingUnsupported`](indexingunsupported.md) — Indexing isn’t supported on the device.
- [`CSIndexError.Code.invalidClientStateError`](invalidclientstateerror.md) — The provided client state data is invalid.
- [`CSIndexError.Code.mismatchedClientState`](mismatchedclientstate.md) — The provided client state did not match the information in the index.
- [`CSIndexError.Code.quotaExceeded`](quotaexceeded.md) — The quota for the bundle has been exceeded.
- [`CSIndexError.Code.remoteConnectionError`](remoteconnectionerror.md) — An error occurred while communicating with the remote process.
- [`CSIndexError.Code.unknownError`](unknownerror.md) — An unknown error occurred.
