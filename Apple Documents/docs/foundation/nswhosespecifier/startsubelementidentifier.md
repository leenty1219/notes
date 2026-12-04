---
title: "startSubelementIdentifier"
path: /documentation/foundation/nswhosespecifier/startsubelementidentifier
url: https://developer.apple.com/documentation/foundation/nswhosespecifier/startsubelementidentifier
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# startSubelementIdentifier

*Instance Property*

Returns the start sub-element identifier for the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var startSubelementIdentifier: NSWhoseSpecifier.SubelementIdentifier { get set }
```

## Return Value

The start sub-element identifier for the receiver.

## See Also

### Accessing information about a whose specifier

- [`endSubelementIdentifier`](endsubelementidentifier.md) — Sets the end sub-element identifier for the specifier to the value of a given sub-element.
- [`endSubelementIndex`](endsubelementindex.md) — Sets the index position of the last sub-element within the range of objects being tested that pass the specifier’s test.
- [`startSubelementIndex`](startsubelementindex.md) — Returns the index position of the first sub-element within the range of objects being tested that pass the receiver’s test.
- [`test`](test.md) — Returns the test object encapsulated by the receiver.
