---
title: "CSSearchQueryError"
path: /documentation/corespotlight/cssearchqueryerror
url: https://developer.apple.com/documentation/corespotlight/cssearchqueryerror
kind: struct
module: Core Spotlight
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+"
---

# CSSearchQueryError

*Structure*

Search query errors returned by Core Spotlight.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+

```swift
struct CSSearchQueryError
```

## Topics

### Getting the error codes

- [`cancelled`](cssearchqueryerror/cancelled.md) — The query stopped because someone canceled it.
- [`indexUnreachable`](cssearchqueryerror/indexunreachable.md) — The index is unreachable.
- [`invalidQuery`](cssearchqueryerror/invalidquery.md) — The query is syntactically invalid or specifies items that your app doesn’t have access to.
- [`unknown`](cssearchqueryerror/unknown.md) — An unknown error occurred.

### Getting codes for query-related errors

- [`CSSearchQueryError.Code`](cssearchqueryerror/code.md) — Error codes that describe reasons a query might fail.

### Getting the error description

- [`errorDomain`](cssearchqueryerror/errordomain.md)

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

- [`CSIndexError`](csindexerror.md) — Index errors returned by Core Spotlight.
- [CSIndex Errors](csindex-errors.md) — Index error codes and error domain.
- [CSSearchQuery Errors](cssearchquery-errors.md) — Search query error codes and error domain.
