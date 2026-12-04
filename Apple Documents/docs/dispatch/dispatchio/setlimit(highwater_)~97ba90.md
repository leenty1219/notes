---
title: "setLimit(highWater:)"
path: /documentation/dispatch/dispatchio/setlimit(highwater:)
url: https://developer.apple.com/documentation/dispatch/dispatchio/setlimit(highwater:)
kind: method
module: Dispatch
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setLimit(highWater:)

*Instance Method*

Sets the maximum number of bytes to process before enqueueing a handler block.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setLimit(highWater high_water: Int)
```

## Parameters

- `high_water`: The maximum number of bytes to read or write before enqueueing the corresponding I/O handler block.

## Discussion

During a read or write operation, the channel uses the high- and low-water mark values to determine how often to enqueue the associated handler block. It enqueues the block when the number of bytes read or written is between these two values.

The default high-water mark for channels is set to `SIZE_MAX`.

## See Also

### Managing the File Descriptor

- [`fileDescriptor`](filedescriptor.md) — Returns the file descriptor associated with the specified channel.
- [`setLimit(lowWater:)`](setlimit(lowwater_)~a37bde.md) — Sets the minimum number of bytes to process before enqueueing a handler block.
- [`setInterval(interval:flags:)`](setinterval(interval_flags_)~5aef25.md) — Sets the interval, in nanoseconds, at which to invoke the I/O handlers for the channel.
- [`DispatchIO.IntervalFlags`](intervalflags.md) — The desired delivery behavior for interval events.
