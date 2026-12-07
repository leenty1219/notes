---
title: "endSubelementIdentifier"
path: /documentation/foundation/nswhosespecifier/endsubelementidentifier
url: https://developer.apple.com/documentation/foundation/nswhosespecifier/endsubelementidentifier
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# endSubelementIdentifier

*Instance Property*

Sets the end sub-element identifier for the specifier to the value of a given sub-element.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var endSubelementIdentifier: NSWhoseSpecifier.SubelementIdentifier { get set }
```

## Parameters

- `subelement`: The end sub-element for the receiver.

## See Also

### Accessing information about a whose specifier

- [`endSubelementIndex`](endsubelementindex.md) — Sets the index position of the last sub-element within the range of objects being tested that pass the specifier’s test.
- [`startSubelementIdentifier`](startsubelementidentifier.md) — Returns the start sub-element identifier for the receiver.
- [`startSubelementIndex`](startsubelementindex.md) — Returns the index position of the first sub-element within the range of objects being tested that pass the receiver’s test.
- [`test`](test.md) — Returns the test object encapsulated by the receiver.
