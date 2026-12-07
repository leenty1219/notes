---
title: "CSIndexError.Code"
path: /documentation/corespotlight/csindexerror/code
url: https://developer.apple.com/documentation/corespotlight/csindexerror/code
kind: enum
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSIndexError.Code

*Enumeration*

Error codes that describe indexing-specific errors.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
enum Code
```

## Topics

### Getting the indexing error codes

- [`CSIndexError.Code.indexUnavailableError`](code/indexunavailableerror.md) — The indexer is unavailable.
- [`CSIndexError.Code.indexingUnsupported`](code/indexingunsupported.md) — Indexing isn’t supported on the device.
- [`CSIndexError.Code.invalidClientStateError`](code/invalidclientstateerror.md) — The provided client state data is invalid.
- [`CSIndexError.Code.invalidItemError`](code/invaliditemerror.md) — The searchable item object is invalid.
- [`CSIndexError.Code.mismatchedClientState`](code/mismatchedclientstate.md) — The provided client state did not match the information in the index.
- [`CSIndexError.Code.quotaExceeded`](code/quotaexceeded.md) — The quota for the bundle has been exceeded.
- [`CSIndexError.Code.remoteConnectionError`](code/remoteconnectionerror.md) — An error occurred while communicating with the remote process.
- [`CSIndexError.Code.unknownError`](code/unknownerror.md) — An unknown error occurred.

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
