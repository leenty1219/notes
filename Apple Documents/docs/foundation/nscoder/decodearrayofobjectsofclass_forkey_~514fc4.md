---
title: "decodeArrayOfObjectsOfClass:forKey:"
path: /documentation/foundation/nscoder/decodearrayofobjectsofclass:forkey:
url: https://developer.apple.com/documentation/foundation/nscoder/decodearrayofobjectsofclass:forkey:
kind: method
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# decodeArrayOfObjectsOfClass:forKey:

*Instance Method*

Decodes the \c NSArray object for the given  \c key, which should be an \c NSArray, containing the given non-collection class (no nested arrays or arrays of dictionaries, etc) from the coder.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```occ
- (NSArray *) decodeArrayOfObjectsOfClass:(Class) cls forKey:(NSString *) key;
```

## Discussion

Requires \c NSSecureCoding otherwise an exception is thrown and sets the \c decodingFailurePolicy to \c NSDecodingFailurePolicySetErrorAndReturn.

Returns \c nil if the object for \c key is not of the expected types, or cannot be decoded, and sets the \c error on the decoder.
