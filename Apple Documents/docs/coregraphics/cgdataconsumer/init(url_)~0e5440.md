---
title: "init(url:)"
path: /documentation/coregraphics/cgdataconsumer/init(url:)
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumer/init(url:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(url:)

*Initializer*

Creates a data consumer that writes data to a location specified by a URL.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(url: CFURL)
```

## Parameters

- `url`: A CFURL object that specifies the data destination.

## Return Value

A new data consumer object. In Objective-C, you’re responsible for releasing this object using [`CGDataConsumerRelease`](../cgdataconsumerrelease.md).

## See Also

### Creating Data Consumers

- [`init(info:cbks:)`](init(info_cbks_)~0dd62c.md) — Creates a data consumer that uses callback functions to write data.
- [`init(data:)`](init(data_)~bd64cf.md) — Creates a data consumer that writes to a CFData object.
- [`CGDataConsumerCallbacks`](../cgdataconsumercallbacks.md) — A structure that contains pointers to callback functions that manage the copying of data for a data consumer.
- [`CGDataConsumerPutBytesCallback`](../cgdataconsumerputbytescallback.md) — Copies data from a Core Graphics-supplied buffer into a data consumer.
- [`CGDataConsumerReleaseInfoCallback`](../cgdataconsumerreleaseinfocallback.md) — Releases any private data or resources associated with the data consumer.
