---
title: "CGDataConsumerPutBytesCallback"
path: /documentation/coregraphics/cgdataconsumerputbytescallback
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumerputbytescallback
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGDataConsumerPutBytesCallback

*Type Alias*

Copies data from a Core Graphics-supplied buffer into a data consumer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGDataConsumerPutBytesCallback = (UnsafeMutableRawPointer?, UnsafeRawPointer, Int) -> Int
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the pointer supplied to [`init(info:cbks:)`](cgdataconsumer/init(info_cbks_)~0dd62c.md).
- `buffer`: The buffer from which you copy the specified number of bytes.
- `count`: The number of bytes to copy.

## Return Value

The number of bytes copied. If no more data can be written to the consumer, you should return `0`.

## Discussion

When Core Graphics is ready to send data to the consumer, your function is called. It should copy the specified number of bytes from `buffer` into some resource under your control—for example, a file.

For information on how to associate your callback function with a data consumer, see [`init(info:cbks:)`](cgdataconsumer/init(info_cbks_)~0dd62c.md) and [`CGDataConsumerCallbacks`](cgdataconsumercallbacks.md).

## See Also

### Creating Data Consumers

- [`init(info:cbks:)`](cgdataconsumer/init(info_cbks_)~0dd62c.md) — Creates a data consumer that uses callback functions to write data.
- [`init(url:)`](cgdataconsumer/init(url_)~0e5440.md) — Creates a data consumer that writes data to a location specified by a URL.
- [`init(data:)`](cgdataconsumer/init(data_)~bd64cf.md) — Creates a data consumer that writes to a CFData object.
- [`CGDataConsumerCallbacks`](cgdataconsumercallbacks.md) — A structure that contains pointers to callback functions that manage the copying of data for a data consumer.
- [`CGDataConsumerReleaseInfoCallback`](cgdataconsumerreleaseinfocallback.md) — Releases any private data or resources associated with the data consumer.
