---
title: "setLimit(lowWater:)"
path: /documentation/dispatch/dispatchio/setlimit(lowwater:)
url: https://developer.apple.com/documentation/dispatch/dispatchio/setlimit(lowwater:)
kind: method
module: Dispatch
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setLimit(lowWater:)

*Instance Method*

Sets the minimum number of bytes to process before enqueueing a handler block.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setLimit(lowWater low_water: Int)
```

## Parameters

- `low_water`: The minimum number of bytes to read or write before enqueueing the corresponding I/O handler block.

## Discussion

During a read or write operation, the channel uses the high- and low-water mark values to determine how often to enqueue the associated handler block. It enqueues the block when the number of bytes read or written is between these two values. The only times when the number of bytes may be less than the low-water mark are when an EOF is reached or the channel interval has the [`DISPATCH_IO_STRICT_INTERVAL`](../dispatch_io_strict_interval.md) flag set.

In practice, your handlers should be designed to handle data blocks that are significantly larger than the current low-water mark. If you always want to process the same amount of data in your handler, set the low- and high-water marks to the same value.

The default low-water mark for channels is unspecified. However, you should assume that partial results can be returned even with this default value. If you want to prevent the return of partial results, set the low-water mark to `SIZE_MAX`.

## See Also

### Managing the File Descriptor

- [`fileDescriptor`](filedescriptor.md) — Returns the file descriptor associated with the specified channel.
- [`setLimit(highWater:)`](setlimit(highwater_)~97ba90.md) — Sets the maximum number of bytes to process before enqueueing a handler block.
- [`setInterval(interval:flags:)`](setinterval(interval_flags_)~5aef25.md) — Sets the interval, in nanoseconds, at which to invoke the I/O handlers for the channel.
- [`DispatchIO.IntervalFlags`](intervalflags.md) — The desired delivery behavior for interval events.
