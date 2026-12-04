---
title: "defaultSubcontainerAttributeKey"
path: /documentation/foundation/nsscriptclassdescription/defaultsubcontainerattributekey
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/defaultsubcontainerattributekey
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# defaultSubcontainerAttributeKey

*Instance Property*

Returns the value of the `DefaultSubcontainerAttribute` entry of the class dictionary from which the receiver was instantiated.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var defaultSubcontainerAttributeKey: String? { get }
```

## Return Value

The value of the default subcontainer attribute entry. Returns `nil` if the there was no such entry.

## See Also

### Getting basic information about the script class

- [`className`](classname.md) — Returns the name of the class the receiver describes, as provided at initialization time.
- [`implementationClassName`](implementationclassname.md) — Returns the name of the Objective-C class instantiated to implement the scripting class.
- [`isLocationRequiredToCreate(forKey:)`](islocationrequiredtocreate(forkey_)~7cc1f6.md) — Returns a Boolean value indicating whether an insertion location must be specified when creating a new object in the specified to-many relationship of the receiver.
- [`suiteName`](suitename.md) — Returns the name of the receiver’s suite.
