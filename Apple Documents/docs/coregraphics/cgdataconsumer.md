---
title: "CGDataConsumer"
path: /documentation/coregraphics/cgdataconsumer
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumer
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGDataConsumer

*Class*

An abstraction for data-writing tasks that eliminates the need to manage a raw memory buffer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGDataConsumer
```

## Overview

Most apps should use [`CGImageDestination`](../imageio/cgimagedestination.md) objects instead.

## Topics

### Creating Data Consumers

- [`init(info:cbks:)`](cgdataconsumer/init(info_cbks_)~0dd62c.md) — Creates a data consumer that uses callback functions to write data.
- [`init(url:)`](cgdataconsumer/init(url_)~0e5440.md) — Creates a data consumer that writes data to a location specified by a URL.
- [`init(data:)`](cgdataconsumer/init(data_)~bd64cf.md) — Creates a data consumer that writes to a CFData object.
- [`CGDataConsumerCallbacks`](cgdataconsumercallbacks.md) — A structure that contains pointers to callback functions that manage the copying of data for a data consumer.
- [`CGDataConsumerPutBytesCallback`](cgdataconsumerputbytescallback.md) — Copies data from a Core Graphics-supplied buffer into a data consumer.
- [`CGDataConsumerReleaseInfoCallback`](cgdataconsumerreleaseinfocallback.md) — Releases any private data or resources associated with the data consumer.

### Working with Core Foundation Types

- [`typeID`](cgdataconsumer/typeid.md) — Returns the Core Foundation type identifier for Core Graphics data consumers.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)

### Utility and Support Classes

- [`CGDataProvider`](cgdataprovider.md) — An abstraction for data-reading tasks that eliminates the need to manage a raw memory buffer.
- [`CGShading`](cgshading.md) — A definition for a smooth transition between colors, controlled by a custom function you provide, for drawing radial and axial gradient fills.
- [`CGGradient`](cggradient.md) — A definition for a smooth transition between colors for drawing radial and axial gradient fills.
- [`CGFunction`](cgfunction.md) — A general facility for defining and using callback functions.
- [`CGPattern`](cgpattern.md) — A 2D pattern to be used for drawing graphics paths.
