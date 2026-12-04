---
title: "LPError.Code"
path: /documentation/linkpresentation/lperror/code
url: https://developer.apple.com/documentation/linkpresentation/lperror/code
kind: enum
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# LPError.Code

*Enumeration*

Possible error values that can be returned from LinkPresentation APIs.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum Code
```

## Topics

### Error cases

- [`LPError.Code.metadataFetchCancelled`](code/metadatafetchcancelled.md) — An error indicating that the metadata fetch was canceled by the client.
- [`LPError.Code.metadataFetchFailed`](code/metadatafetchfailed.md) — An error indicating that a metadata fetch failed.
- [`LPError.Code.metadataFetchTimedOut`](code/metadatafetchtimedout.md) — An error indicating that the metadata fetch took longer than allowed.
- [`LPError.Code.unknown`](code/unknown.md) — An unknown error.

### Enumeration Cases

- [`LPError.Code.metadataFetchNotAllowed`](code/metadatafetchnotallowed.md) — An error indicating that the metadata fetch was not allowed due to system policies.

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

## See Also

### Errors

- [`LPError`](../lperror.md) — An error returned by the LinkPresentation framework.
- [`LPErrorDomain`](../lperrordomain.md) — The domain for Link Presentation errors.
