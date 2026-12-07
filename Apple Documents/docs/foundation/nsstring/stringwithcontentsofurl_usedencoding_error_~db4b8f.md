---
title: "stringWithContentsOfURL:usedEncoding:error:"
path: /documentation/foundation/nsstring/stringwithcontentsofurl:usedencoding:error:
url: https://developer.apple.com/documentation/foundation/nsstring/stringwithcontentsofurl:usedencoding:error:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stringWithContentsOfURL:usedEncoding:error:

*Type Method*

Returns a string created by reading data from the file at a given URL and returns by reference the encoding used to interpret the data.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) stringWithContentsOfURL:(NSURL *) url usedEncoding:(NSStringEncoding *) enc error:(NSError **) error;
```
