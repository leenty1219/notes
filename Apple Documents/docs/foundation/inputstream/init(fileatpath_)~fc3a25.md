---
title: "init(fileAtPath:)"
path: /documentation/foundation/inputstream/init(fileatpath:)
url: https://developer.apple.com/documentation/foundation/inputstream/init(fileatpath:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(fileAtPath:)

*Initializer*

Initializes and returns an `NSInputStream` object that reads data from the file at a given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init?(fileAtPath path: String)
```

## Parameters

- `path`: The path to the file.

## Return Value

An initialized `NSInputStream` object that reads data from the file at `path`.

## Discussion

The stream must be opened before it can be used.

## See Also

### Creating Streams

- [`init(data:)`](init(data_)~bd64cf.md) — Initializes and returns an `NSInputStream` object for reading from a given `NSData` object.
- [`init(url:)`](init(url_)-1lfmj~14f71a.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given URL.
