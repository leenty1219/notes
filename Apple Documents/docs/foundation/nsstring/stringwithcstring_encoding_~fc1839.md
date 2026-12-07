---
title: "stringWithCString:encoding:"
path: /documentation/foundation/nsstring/stringwithcstring:encoding:
url: https://developer.apple.com/documentation/foundation/nsstring/stringwithcstring:encoding:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stringWithCString:encoding:

*Type Method*

Returns a string containing the bytes in a given C array, interpreted according to a given encoding.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) stringWithCString:(const char *) cString encoding:(NSStringEncoding) enc;
```
