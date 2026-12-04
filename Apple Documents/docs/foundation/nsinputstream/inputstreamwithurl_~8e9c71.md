---
title: "inputStreamWithURL:"
path: /documentation/foundation/nsinputstream/inputstreamwithurl:
url: https://developer.apple.com/documentation/foundation/nsinputstream/inputstreamwithurl:
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# inputStreamWithURL:

*Type Method*

Creates and returns an initialized `NSInputStream` object that reads data from the file at a given URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) inputStreamWithURL:(NSURL *) url;
```

## Parameters

- `url`: The URL to the file.

## Discussion

The stream must be opened before it can be used.
