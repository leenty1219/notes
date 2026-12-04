---
title: "init(url:)"
path: /documentation/foundation/inputstream/init(url:)-1lfmj
url: https://developer.apple.com/documentation/foundation/inputstream/init(url:)-1lfmj
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(url:)

*Initializer*

Initializes and returns an `NSInputStream` object that reads data from the file at a given URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(url: URL)
```

## Parameters

- `url`: The URL to the file.

## Return Value

An initialized `NSInputStream` object that reads data from the file at `url`.

## Discussion

The stream must be opened before it can be used.

## See Also

### Creating Streams

- [`init(data:)`](init(data_)~bd64cf.md) — Initializes and returns an `NSInputStream` object for reading from a given `NSData` object.
- [`init(fileAtPath:)`](init(fileatpath_)~fc3a25.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given path.
