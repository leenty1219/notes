---
title: "stringWithUTF8String:"
path: /documentation/foundation/nsstring/stringwithutf8string:
url: https://developer.apple.com/documentation/foundation/nsstring/stringwithutf8string:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stringWithUTF8String:

*Type Method*

Returns a string created by copying the data from a given C array of UTF8-encoded bytes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) stringWithUTF8String:(const char *) nullTerminatedCString;
```
