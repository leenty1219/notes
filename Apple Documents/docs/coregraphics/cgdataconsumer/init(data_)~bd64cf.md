---
title: "init(data:)"
path: /documentation/coregraphics/cgdataconsumer/init(data:)
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumer/init(data:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(data:)

*Initializer*

Creates a data consumer that writes to a CFData object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(data: CFMutableData)
```

## Parameters

- `data`: The CFData object to write to.

## Return Value

A new data consumer object. In Objective-C, you’re responsible for releasing this object using [`CGDataConsumerRelease`](../cgdataconsumerrelease.md).

## Discussion

You can use this function when you need to represent Core Graphics data as a [`CFData`](../../corefoundation/cfdata.md) type. For example, you might create a [`CFData`](../../corefoundation/cfdata.md) object that you then copy to the pasteboard.

## See Also

### Creating Data Consumers

- [`init(info:cbks:)`](init(info_cbks_)~0dd62c.md) — Creates a data consumer that uses callback functions to write data.
- [`init(url:)`](init(url_)~0e5440.md) — Creates a data consumer that writes data to a location specified by a URL.
- [`CGDataConsumerCallbacks`](../cgdataconsumercallbacks.md) — A structure that contains pointers to callback functions that manage the copying of data for a data consumer.
- [`CGDataConsumerPutBytesCallback`](../cgdataconsumerputbytescallback.md) — Copies data from a Core Graphics-supplied buffer into a data consumer.
- [`CGDataConsumerReleaseInfoCallback`](../cgdataconsumerreleaseinfocallback.md) — Releases any private data or resources associated with the data consumer.
