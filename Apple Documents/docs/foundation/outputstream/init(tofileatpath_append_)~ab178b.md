---
title: "init(toFileAtPath:append:)"
path: /documentation/foundation/outputstream/init(tofileatpath:append:)
url: https://developer.apple.com/documentation/foundation/outputstream/init(tofileatpath:append:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(toFileAtPath:append:)

*Initializer*

Returns an initialized output stream for writing to a specified file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init?(toFileAtPath path: String, append shouldAppend: Bool)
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

- [`toMemory()`](tomemory().md) — Creates and returns an initialized output stream that will write stream data to memory.
- [`init(toMemory:)`](init(tomemory_)~69e2c4.md) — Returns an initialized output stream that will write to memory.
- [`init(toBuffer:capacity:)`](init(tobuffer_capacity_)~3c04f2.md) — Returns an initialized output stream that can write to a provided buffer.
- [`init(url:append:)`](init(url_append_)-5soau~f2174d.md) — Returns an initialized output stream for writing to a specified URL.
