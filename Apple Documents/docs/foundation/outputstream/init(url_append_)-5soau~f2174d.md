---
title: "init(url:append:)"
path: /documentation/foundation/outputstream/init(url:append:)-5soau
url: https://developer.apple.com/documentation/foundation/outputstream/init(url:append:)-5soau
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(url:append:)

*Initializer*

Returns an initialized output stream for writing to a specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(url: URL, append shouldAppend: Bool)
```

## Parameters

- `url`: The URL to the file the output stream will write to.
- `shouldAppend`: [`true`](../../swift/true.md) if newly written data should be appended to any existing file contents, otherwise [`false`](../../swift/false.md).

## Return Value

An initialized output stream that can write to `url`.

## Discussion

The stream must be opened before it can be used.

## See Also

### Creating Streams

- [`toMemory()`](tomemory().md) — Creates and returns an initialized output stream that will write stream data to memory.
- [`init(toMemory:)`](init(tomemory_)~69e2c4.md) — Returns an initialized output stream that will write to memory.
- [`init(toBuffer:capacity:)`](init(tobuffer_capacity_)~3c04f2.md) — Returns an initialized output stream that can write to a provided buffer.
- [`init(toFileAtPath:append:)`](init(tofileatpath_append_)~ab178b.md) — Returns an initialized output stream for writing to a specified file.
