---
title: "descriptionInStringsFileFormat"
path: /documentation/foundation/nsdictionary/descriptioninstringsfileformat
url: https://developer.apple.com/documentation/foundation/nsdictionary/descriptioninstringsfileformat
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# descriptionInStringsFileFormat

*Instance Property*

A string that represents the contents of the dictionary, formatted in `.strings` file format.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var descriptionInStringsFileFormat: String { get }
```

## Discussion

The order in which the entries are listed is undefined.

This method fails unless the dictionary can be represented by a strings resource file. For details, see [String Resources](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/LoadingResources/Strings/Strings.html#//apple_ref/doc/uid/10000051i-CH6) in [Resource Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/LoadingResources/Introduction/Introduction.html#//apple_ref/doc/uid/10000051i).

## See Also

### Describing a Dictionary

- [`description`](description.md) — A string that represents the contents of the dictionary, formatted as a property list.
- [`description(withLocale:)`](description(withlocale_)~61f96a.md) — Returns a string object that represents the contents of the dictionary, formatted as a property list.
- [`description(withLocale:indent:)`](description(withlocale_indent_)~f1fc92.md) — Returns a string object that represents the contents of the dictionary, formatted as a property list.
