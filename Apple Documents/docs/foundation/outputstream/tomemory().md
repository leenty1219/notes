---
title: "toMemory()"
path: /documentation/foundation/outputstream/tomemory()
url: https://developer.apple.com/documentation/foundation/outputstream/tomemory()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# toMemory()

*Type Method*

Creates and returns an initialized output stream that will write stream data to memory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func toMemory() -> Self
```

## Return Value

An initialized output stream that will write stream data to memory.

## Discussion

The stream must be opened before it can be used.

You retrieve the contents of the memory stream by sending the message [`property(forKey:)`](../stream/property(forkey_)~a50f73.md) to the receiver with an argument of `NSStreamDataWrittenToMemoryStreamKey`.

## See Also

### Related Documentation

- [Stream Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Streams/Streams.html#//apple_ref/doc/uid/10000188i)

### Creating Streams

- [`init(toMemory:)`](init(tomemory_)~69e2c4.md) — Returns an initialized output stream that will write to memory.
- [`init(toBuffer:capacity:)`](init(tobuffer_capacity_)~3c04f2.md) — Returns an initialized output stream that can write to a provided buffer.
- [`init(toFileAtPath:append:)`](init(tofileatpath_append_)~ab178b.md) — Returns an initialized output stream for writing to a specified file.
- [`init(url:append:)`](init(url_append_)-5soau~f2174d.md) — Returns an initialized output stream for writing to a specified URL.
