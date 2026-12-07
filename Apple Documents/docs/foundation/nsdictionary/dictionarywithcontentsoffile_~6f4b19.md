---
title: "dictionaryWithContentsOfFile:"
path: /documentation/foundation/nsdictionary/dictionarywithcontentsoffile:
url: https://developer.apple.com/documentation/foundation/nsdictionary/dictionarywithcontentsoffile:
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# dictionaryWithContentsOfFile:

*Type Method*

Creates a dictionary using the keys and values found in a file specified by a given path.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```occ
+ (NSDictionary<id,id> *) dictionaryWithContentsOfFile:(NSString *) path;
```

## Parameters

- `path`: A full or relative pathname. The file identified by `path` must contain a string representation of a property list whose root object is a dictionary.

## Return Value

A new dictionary that contains the dictionary at `path`, or `nil` if there is a file error or if the contents of the file are an invalid representation of a dictionary.

## Discussion

The dictionary representation in the file identified by `path` must contain only property list objects (`NSString`, `NSData`, `NSDate`, `NSNumber`, `NSArray`, or `NSDictionary` objects). For more details, see [Property List Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/Introduction/Introduction.html#//apple_ref/doc/uid/10000048i). The objects contained by this dictionary are immutable, even if the dictionary is mutable.

## See Also

### Creating a Dictionary from an External Source

- [`dictionaryWithContentsOfURL:error:`](dictionarywithcontentsofurl_error_~930d70.md) — Creates a dictionary using the keys and values found in a resource specified by a given URL.
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a newly allocated dictionary using the keys and values found in a file at a given path. *(deprecated)*
