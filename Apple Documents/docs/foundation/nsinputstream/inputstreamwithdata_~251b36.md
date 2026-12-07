---
title: "inputStreamWithData:"
path: /documentation/foundation/nsinputstream/inputstreamwithdata:
url: https://developer.apple.com/documentation/foundation/nsinputstream/inputstreamwithdata:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# inputStreamWithData:

*Type Method*

Creates and returns an initialized `NSInputStream` object for reading from a given `NSData` object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) inputStreamWithData:(NSData *) data;
```

## Parameters

- `data`: The data object from which to read. The contents of `data` are copied.

## Return Value

An initialized `NSInputStream` object for reading from `data`. If `data` is not an NSData object, this method returns `nil`.

## Discussion

The stream must be opened before it can be used.

## See Also

### Related Documentation

- [Stream Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Streams/Streams.html#//apple_ref/doc/uid/10000188i)

### Creating Streams

- [`inputStreamWithFileAtPath:`](inputstreamwithfileatpath_~fe475b.md) — Creates and returns an initialized `NSInputStream` object that reads data from the file at a given path.
- [`init(data:)`](../inputstream/init(data_)~bd64cf.md) — Initializes and returns an `NSInputStream` object for reading from a given `NSData` object.
- [`init(fileAtPath:)`](../inputstream/init(fileatpath_)~fc3a25.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given path.
- [`init(url:)`](../inputstream/init(url_)-1lfmj~14f71a.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given URL.
