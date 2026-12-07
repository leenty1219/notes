---
title: "inputStreamWithFileAtPath:"
path: /documentation/foundation/nsinputstream/inputstreamwithfileatpath:
url: https://developer.apple.com/documentation/foundation/nsinputstream/inputstreamwithfileatpath:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# inputStreamWithFileAtPath:

*Type Method*

Creates and returns an initialized `NSInputStream` object that reads data from the file at a given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) inputStreamWithFileAtPath:(NSString *) path;
```

## Parameters

- `path`: The path to the file.

## Return Value

An initialized `NSInputStream` object that reads data from the file at `path`.

## Discussion

The stream must be opened before it can be used.

## See Also

### Creating Streams

- [`inputStreamWithData:`](inputstreamwithdata_~251b36.md) — Creates and returns an initialized `NSInputStream` object for reading from a given `NSData` object.
- [`init(data:)`](../inputstream/init(data_)~bd64cf.md) — Initializes and returns an `NSInputStream` object for reading from a given `NSData` object.
- [`init(fileAtPath:)`](../inputstream/init(fileatpath_)~fc3a25.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given path.
- [`init(url:)`](../inputstream/init(url_)-1lfmj~14f71a.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given URL.
