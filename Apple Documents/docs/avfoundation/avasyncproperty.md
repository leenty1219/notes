---
title: "AVAsyncProperty"
path: /documentation/avfoundation/avasyncproperty
url: https://developer.apple.com/documentation/avfoundation/avasyncproperty
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVAsyncProperty

*Class*

An asynchronous property that constrains its type and value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class AVAsyncProperty<Root, Value>
```

## Mentioned in

- [Loading media data asynchronously](loading-media-data-asynchronously.md)

## Overview

This class subclasses [`AVPartialAsyncProperty`](avpartialasyncproperty.md) to provide a type constraint on the property value.

## Topics

### Accessing the status

- [`AVAsyncProperty.Status`](avasyncproperty/status.md) — Loaded status values for asynchronous properties.

## Relationships

### Inherits From

- [`AVPartialAsyncProperty`](avpartialasyncproperty.md) — An asynchronous property that constrains its type.

### Conforms To

- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Property loading

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`AVPartialAsyncProperty`](avpartialasyncproperty.md) — An asynchronous property that constrains its type.
- [`AVAnyAsyncProperty`](avanyasyncproperty.md) — A base class for asynchronous properties.
