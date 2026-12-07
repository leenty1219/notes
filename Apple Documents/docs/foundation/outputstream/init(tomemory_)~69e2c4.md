---
title: "init(toMemory:)"
path: /documentation/foundation/outputstream/init(tomemory:)
url: https://developer.apple.com/documentation/foundation/outputstream/init(tomemory:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(toMemory:)

*Initializer*

Returns an initialized output stream that will write to memory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(toMemory: ())
```

## Return Value

An initialized output stream that will write stream data to memory.

## Discussion

The stream must be opened before it can be used.

The contents of the memory stream are retrieved by passing the constant `NSStreamDataWrittenToMemoryStreamKey` to [`property(forKey:)`](../stream/property(forkey_)~a50f73.md).

## See Also

### Creating Streams

- [`toMemory()`](tomemory().md) — Creates and returns an initialized output stream that will write stream data to memory.
- [`init(toBuffer:capacity:)`](init(tobuffer_capacity_)~3c04f2.md) — Returns an initialized output stream that can write to a provided buffer.
- [`init(toFileAtPath:append:)`](init(tofileatpath_append_)~ab178b.md) — Returns an initialized output stream for writing to a specified file.
- [`init(url:append:)`](init(url_append_)-5soau~f2174d.md) — Returns an initialized output stream for writing to a specified URL.
