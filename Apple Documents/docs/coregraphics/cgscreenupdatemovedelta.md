---
title: "CGScreenUpdateMoveDelta"
path: /documentation/coregraphics/cgscreenupdatemovedelta
url: https://developer.apple.com/documentation/coregraphics/cgscreenupdatemovedelta
kind: struct
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGScreenUpdateMoveDelta

*Structure*

The distance, in pixel units, that an onscreen region moves.

**Availability:** Mac Catalyst, macOS

```swift
struct CGScreenUpdateMoveDelta
```

## Overview

Move operation notifications are restricted to changes that move a region by an integer number of pixels. The fields `dX` and `dY` describe the direction of movement:

- Positive values of `dX` indicate movement to the right.
- Negative values of `dX` indicate movement to the left.
- Positive values of `dY` indicate movement downward.
- Negative values of `dY` indicate movement upward.

## Topics

### Initializers

- [`init()`](cgscreenupdatemovedelta/init().md)
- [`init(dX:dY:)`](cgscreenupdatemovedelta/init(dx_dy_)~ec219f.md)

### Instance Properties

- [`dX`](cgscreenupdatemovedelta/dx.md)
- [`dY`](cgscreenupdatemovedelta/dy.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Structures

- [`CGPSConverter`](cgpsconverter.md) — An opaque data type used to convert PostScript data to PDF data.
- [`CGCaptureOptions`](cgcaptureoptions.md) — Configuration parameters that are used when capturing displays.
- [`CGConfigureOption`](cgconfigureoption.md) — The scope of the changes in a display configuration transaction.
- [`CGDeviceColor`](cgdevicecolor.md)
- [`CGDisplayChangeSummaryFlags`](cgdisplaychangesummaryflags.md) — The configuration parameters that are passed to a display reconfiguration callback function.
- [`CGEventFilterMask`](cgeventfiltermask.md) — Specify masks for classes of low-level events that can be filtered during event suppression states.
- [`CGEventFlags`](cgeventflags.md) — Constants that indicate the modifier key state at the time an event is created, as well as other event-related states.
- [`CGEventTapInformation`](cgeventtapinformation.md) — Defines the structure used to report information about event taps.
- [`CGScreenUpdateOperation`](cgscreenupdateoperation.md) — Types of screen-update operations.
- [`CGWindowImageOption`](cgwindowimageoption.md) — The data type to use to specify the type of image to be generated for a window.
- [`CGWindowListOption`](cgwindowlistoption.md) — The data type used to specify the options for gathering a list of windows.
- [`CGColorBufferFormat`](cgcolorbufferformat.md)
- [`CGColorDataFormat`](cgcolordataformat.md)
- [`CGPDFAccessPermissions`](cgpdfaccesspermissions.md)
- [`CGPSConverterCallbacks`](cgpsconvertercallbacks.md) — A structure for holding the callbacks provided when you create a PostScript converter object.
