---
title: "NSFileAccessIntent"
path: /documentation/foundation/nsfileaccessintent
url: https://developer.apple.com/documentation/foundation/nsfileaccessintent
kind: class
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSFileAccessIntent

*Class*

The details of a coordinated-read or coordinated-write operation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSFileAccessIntent
```

## Overview

Use this class when performing asynchronous operations with a file coordinator using the coordinator’s [`coordinate(with:queue:byAccessor:)`](nsfilecoordinator/coordinate(with_queue_byaccessor_)~5b8f66.md) method.

## Topics

### Creating a File Access Intent

- [`readingIntent(with:options:)`](nsfileaccessintent/readingintent(with_options_)~496db7.md) — Returns a file access intent object for reading the given URL with the provided options.
- [`writingIntent(with:options:)`](nsfileaccessintent/writingintent(with_options_)~7ca5f9.md) — Returns a file access intent object for writing to the given URL with the provided options.

### Accessing the Current URL

- [`url`](nsfileaccessintent/url.md) — The current URL for the item managed by the file access intent instance. (read-only)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Coordinated file access

- [`NSFilePresenter`](nsfilepresenter.md) — The interface a file coordinator uses to inform an object presenting a file about changes to that file made elsewhere in the system.
- [`NSFileCoordinator`](nsfilecoordinator.md) — An object that coordinates the reading and writing of files and directories among file presenters.
