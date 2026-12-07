---
title: "CSIndexError"
path: /documentation/corespotlight/csindexerror
url: https://developer.apple.com/documentation/corespotlight/csindexerror
kind: struct
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSIndexError

*Structure*

Index errors returned by Core Spotlight.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
struct CSIndexError
```

## Topics

### Getting the error codes

- [`indexUnavailableError`](csindexerror/indexunavailableerror.md) — The indexer is unavailable.
- [`indexingUnsupported`](csindexerror/indexingunsupported.md) — Indexing isn’t supported on the device.
- [`invalidClientStateError`](csindexerror/invalidclientstateerror.md) — The provided client state data is invalid.
- [`invalidItemError`](csindexerror/invaliditemerror.md) — The searchable item object is invalid.
- [`mismatchedClientState`](csindexerror/mismatchedclientstate.md) — The provided client state did not match the information in the index.
- [`quotaExceeded`](csindexerror/quotaexceeded.md) — The quota for the bundle has been exceeded.
- [`remoteConnectionError`](csindexerror/remoteconnectionerror.md) — An error occurred while communicating with the remote process.
- [`unknownError`](csindexerror/unknownerror.md) — An unknown error occurred.

### Getting codes for indexing errors

- [`CSIndexError.Code`](csindexerror/code.md) — Error codes that describe indexing-specific errors.

### Getting the error description

- [`errorDomain`](csindexerror/errordomain.md)

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`CSSearchQueryError`](cssearchqueryerror.md) — Search query errors returned by Core Spotlight.
- [CSIndex Errors](csindex-errors.md) — Index error codes and error domain.
- [CSSearchQuery Errors](cssearchquery-errors.md) — Search query error codes and error domain.
