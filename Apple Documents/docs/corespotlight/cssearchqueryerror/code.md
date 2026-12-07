---
title: "CSSearchQueryError.Code"
path: /documentation/corespotlight/cssearchqueryerror/code
url: https://developer.apple.com/documentation/corespotlight/cssearchqueryerror/code
kind: enum
module: Core Spotlight
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+"
---

# CSSearchQueryError.Code

*Enumeration*

Error codes that describe reasons a query might fail.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+

```swift
enum Code
```

## Topics

### Getting the error codes

- [`CSSearchQueryError.Code.cancelled`](code/cancelled.md) — The query stopped because someone canceled it.
- [`CSSearchQueryError.Code.indexUnreachable`](code/indexunreachable.md) — The index is unreachable.
- [`CSSearchQueryError.Code.invalidQuery`](code/invalidquery.md) — The query is syntactically invalid or specifies items that your app doesn’t have access to.
- [`CSSearchQueryError.Code.unknown`](code/unknown.md) — An unknown error occurred.

### Creating a query error

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
