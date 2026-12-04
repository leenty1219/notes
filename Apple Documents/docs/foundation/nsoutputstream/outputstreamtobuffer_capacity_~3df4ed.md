---
title: "outputStreamToBuffer:capacity:"
path: /documentation/foundation/nsoutputstream/outputstreamtobuffer:capacity:
url: https://developer.apple.com/documentation/foundation/nsoutputstream/outputstreamtobuffer:capacity:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# outputStreamToBuffer:capacity:

*Type Method*

Creates and returns an initialized output stream that can write to a provided buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) outputStreamToBuffer:(uint8_t *) buffer capacity:(NSUInteger) capacity;
```

## Parameters

- `buffer`: The buffer the output stream will write to.
- `capacity`: The size of the buffer in bytes.

## Return Value

An initialized output stream that can write to `buffer`.

## Discussion

The stream must be opened before it can be used.

When the number of bytes written to `buffer` has reached `capacity`, the stream’s [`streamStatus`](../stream/streamstatus.md) will return `NSStreamStatusAtEnd`.

## See Also

### Creating Streams

- [`toMemory()`](../outputstream/tomemory().md) — Creates and returns an initialized output stream that will write stream data to memory.
- [`outputStreamToFileAtPath:append:`](outputstreamtofileatpath_append_~de5eef.md) — Creates and returns an initialized output stream for writing to a specified file.
- [`init(toMemory:)`](../outputstream/init(tomemory_)~69e2c4.md) — Returns an initialized output stream that will write to memory.
- [`init(toBuffer:capacity:)`](../outputstream/init(tobuffer_capacity_)~3c04f2.md) — Returns an initialized output stream that can write to a provided buffer.
- [`init(toFileAtPath:append:)`](../outputstream/init(tofileatpath_append_)~ab178b.md) — Returns an initialized output stream for writing to a specified file.
- [`init(url:append:)`](../outputstream/init(url_append_)-5soau~f2174d.md) — Returns an initialized output stream for writing to a specified URL.
