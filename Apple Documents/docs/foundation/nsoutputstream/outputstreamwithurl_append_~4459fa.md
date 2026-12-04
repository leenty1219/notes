---
title: "outputStreamWithURL:append:"
path: /documentation/foundation/nsoutputstream/outputstreamwithurl:append:
url: https://developer.apple.com/documentation/foundation/nsoutputstream/outputstreamwithurl:append:
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# outputStreamWithURL:append:

*Type Method*

Creates and returns an initialized output stream for writing to a specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) outputStreamWithURL:(NSURL *) url append:(BOOL) shouldAppend;
```

## Parameters

- `url`: The URL to the file the output stream will write to.
- `shouldAppend`: `YES` if newly written data should be appended to any existing file contents, otherwise `NO`.

## Discussion

The stream must be opened before it can be used.
