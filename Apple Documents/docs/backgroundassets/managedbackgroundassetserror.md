---
title: "ManagedBackgroundAssetsError"
path: /documentation/backgroundassets/managedbackgroundassetserror
url: https://developer.apple.com/documentation/backgroundassets/managedbackgroundassetserror
kind: enum
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# ManagedBackgroundAssetsError

*Enumeration*

An error for a managed asset pack.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
enum ManagedBackgroundAssetsError
```

## Topics

### Errors

- [`ManagedBackgroundAssetsError.assetPackNotFound(withID:)`](managedbackgroundassetserror/assetpacknotfound(withid_)~97b37c.md) — An error that’s thrown when the system can’t find an asset pack with the given ID.
- [`ManagedBackgroundAssetsError.fileNotFound(at:)`](managedbackgroundassetserror/filenotfound(at_)~89c0ba.md) — An error that’s thrown when the system can’t find a file at the specified path.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`LocalizedError`](../foundation/localizederror.md) — A specialized error that provides localized messages describing the error and why it occurred.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`BAErrorDomain`](baerrordomain.md)
- [`BAErrorCode`](baerrorcode.md)
- [`AssetPackManager.LocalAvailabilityError`](assetpackmanager/localavailabilityerror.md) — An error that provides information about local asset pack availability, distinguishing between successes and failures.
