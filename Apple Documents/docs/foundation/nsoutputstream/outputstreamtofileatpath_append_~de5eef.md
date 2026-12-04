---
title: "outputStreamToFileAtPath:append:"
path: /documentation/foundation/nsoutputstream/outputstreamtofileatpath:append:
url: https://developer.apple.com/documentation/foundation/nsoutputstream/outputstreamtofileatpath:append:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# outputStreamToFileAtPath:append:

*Type Method*

Creates and returns an initialized output stream for writing to a specified file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) outputStreamToFileAtPath:(NSString *) path append:(BOOL) shouldAppend;
```

## Parameters

- `path`: The path to the file the output stream will write to.
- `shouldAppend`: [`true`](../../swift/true.md) if newly written data should be appended to any existing file contents, otherwise [`false`](../../swift/false.md).

## Return Value

An initialized output stream that can write to `path`.

## Discussion

The stream must be opened before it can be used.

## See Also

### Creating Streams

- [`toMemory()`](../outputstream/tomemory().md) — Creates and returns an initialized output stream that will write stream data to memory.
- [`outputStreamToBuffer:capacity:`](outputstreamtobuffer_capacity_~3df4ed.md) — Creates and returns an initialized output stream that can write to a provided buffer.
- [`init(toMemory:)`](../outputstream/init(tomemory_)~69e2c4.md) — Returns an initialized output stream that will write to memory.
- [`init(toBuffer:capacity:)`](../outputstream/init(tobuffer_capacity_)~3c04f2.md) — Returns an initialized output stream that can write to a provided buffer.
- [`init(toFileAtPath:append:)`](../outputstream/init(tofileatpath_append_)~ab178b.md) — Returns an initialized output stream for writing to a specified file.
- [`init(url:append:)`](../outputstream/init(url_append_)-5soau~f2174d.md) — Returns an initialized output stream for writing to a specified URL.
