---
title: "init(data:)"
path: /documentation/foundation/inputstream/init(data:)
url: https://developer.apple.com/documentation/foundation/inputstream/init(data:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(data:)

*Initializer*

Initializes and returns an `NSInputStream` object for reading from a given `NSData` object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(data: Data)
```

## Parameters

- `data`: The data object from which to read. The contents of `data` are copied.

## Return Value

An initialized `NSInputStream` object for reading from `data`.

## Discussion

The stream must be opened before it can be used.

## See Also

### Creating Streams

- [`init(fileAtPath:)`](init(fileatpath_)~fc3a25.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given path.
- [`init(url:)`](init(url_)-1lfmj~14f71a.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given URL.
