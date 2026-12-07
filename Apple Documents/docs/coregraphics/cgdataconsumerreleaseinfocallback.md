---
title: "CGDataConsumerReleaseInfoCallback"
path: /documentation/coregraphics/cgdataconsumerreleaseinfocallback
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumerreleaseinfocallback
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGDataConsumerReleaseInfoCallback

*Type Alias*

Releases any private data or resources associated with the data consumer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGDataConsumerReleaseInfoCallback = (UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the same pointer you supplied to [`init(info:cbks:)`](cgdataconsumer/init(info_cbks_)~0dd62c.md).

## Discussion

When Core Graphics frees a data consumer that has an associated release function, the release function is called.

For information on how to associate your callback function with a data consumer, see [`init(info:cbks:)`](cgdataconsumer/init(info_cbks_)~0dd62c.md) and [`CGDataConsumerCallbacks`](cgdataconsumercallbacks.md).

## See Also

### Creating Data Consumers

- [`init(info:cbks:)`](cgdataconsumer/init(info_cbks_)~0dd62c.md) — Creates a data consumer that uses callback functions to write data.
- [`init(url:)`](cgdataconsumer/init(url_)~0e5440.md) — Creates a data consumer that writes data to a location specified by a URL.
- [`init(data:)`](cgdataconsumer/init(data_)~bd64cf.md) — Creates a data consumer that writes to a CFData object.
- [`CGDataConsumerCallbacks`](cgdataconsumercallbacks.md) — A structure that contains pointers to callback functions that manage the copying of data for a data consumer.
- [`CGDataConsumerPutBytesCallback`](cgdataconsumerputbytescallback.md) — Copies data from a Core Graphics-supplied buffer into a data consumer.
