---
title: "LPError"
path: /documentation/linkpresentation/lperror
url: https://developer.apple.com/documentation/linkpresentation/lperror
kind: struct
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# LPError

*Structure*

An error returned by the LinkPresentation framework.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct LPError
```

## Topics

### Error details

- [`errorCode`](lperror/errorcode.md) — A code for the error.
- [`errorUserInfo`](lperror/erroruserinfo.md)

### Error domain

- [`errorDomain`](lperror/errordomain.md) — The domain for the error.
- [`LPErrorDomain`](lperrordomain.md) — The domain for Link Presentation errors.

### Error codes

- [`metadataFetchCancelled`](lperror/metadatafetchcancelled.md) — An error indicating that the metadata fetch was canceled by the client.
- [`metadataFetchFailed`](lperror/metadatafetchfailed.md) — An error indicating that a metadata fetch failed.
- [`metadataFetchTimedOut`](lperror/metadatafetchtimedout.md) — An error indicating that the metadata fetch took longer than allowed.
- [`unknown`](lperror/unknown.md)
- [`LPError.Code`](lperror/code.md) — Possible error values that can be returned from LinkPresentation APIs.

### Type Properties

- [`metadataFetchNotAllowed`](lperror/metadatafetchnotallowed.md)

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

- [`LPError.Code`](lperror/code.md) — Possible error values that can be returned from LinkPresentation APIs.
- [`LPErrorDomain`](lperrordomain.md) — The domain for Link Presentation errors.
