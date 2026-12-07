---
title: "AssetPackManager.LocalAvailabilityError"
path: /documentation/backgroundassets/assetpackmanager/localavailabilityerror
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/localavailabilityerror
kind: struct
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AssetPackManager.LocalAvailabilityError

*Structure*

An error that provides information about local asset pack availability, distinguishing between successes and failures.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
struct LocalAvailabilityError
```

## Mentioned in

- [Reducing download and storage demands with localized asset packs](../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## Overview

Inspect the [`successes`](localavailabilityerror/successes.md) property to determine the asset packs for which the system successfully ensured availability. The [`failures`](localavailabilityerror/failures.md) property provides a dictionary that maps from asset packs to errors that detail why the system couldn’t ensure their local availability.

## Topics

### Accessing availability status

- [`successes`](localavailabilityerror/successes.md) — A set of asset packs for which the system successfully ensured local availability.
- [`failures`](localavailabilityerror/failures.md) — A dictionary that maps asset packs to errors describing why the system couldn’t ensure their local availability.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Error`](../../swift/error.md) — A type representing an error value that can be thrown.
- [`LocalizedError`](../../foundation/localizederror.md) — A specialized error that provides localized messages describing the error and why it occurred.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`ManagedBackgroundAssetsError`](../managedbackgroundassetserror.md) — An error for a managed asset pack.
- [`BAErrorDomain`](../baerrordomain.md)
- [`BAErrorCode`](../baerrorcode.md)
