---
title: "AVAnyAsyncProperty"
path: /documentation/avfoundation/avanyasyncproperty
url: https://developer.apple.com/documentation/avfoundation/avanyasyncproperty
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVAnyAsyncProperty

*Class*

A base class for asynchronous properties.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class AVAnyAsyncProperty
```

## Overview

This class defines the base class for property identifiers.

## Relationships

### Inherited By

- [`AVPartialAsyncProperty`](avpartialasyncproperty.md) — An asynchronous property that constrains its type.

### Conforms To

- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Property loading

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`AVAsyncProperty`](avasyncproperty.md) — An asynchronous property that constrains its type and value.
- [`AVPartialAsyncProperty`](avpartialasyncproperty.md) — An asynchronous property that constrains its type.
