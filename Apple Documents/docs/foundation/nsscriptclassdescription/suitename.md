---
title: "suiteName"
path: /documentation/foundation/nsscriptclassdescription/suitename
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/suitename
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# suiteName

*Instance Property*

Returns the name of the receiver’s suite.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var suiteName: String? { get }
```

## Return Value

The receiver’s suite name. Within an application’s scriptability information, named suites contain related sets of information.

## See Also

### Getting basic information about the script class

- [`className`](classname.md) — Returns the name of the class the receiver describes, as provided at initialization time.
- [`defaultSubcontainerAttributeKey`](defaultsubcontainerattributekey.md) — Returns the value of the `DefaultSubcontainerAttribute` entry of the class dictionary from which the receiver was instantiated.
- [`implementationClassName`](implementationclassname.md) — Returns the name of the Objective-C class instantiated to implement the scripting class.
- [`isLocationRequiredToCreate(forKey:)`](islocationrequiredtocreate(forkey_)~7cc1f6.md) — Returns a Boolean value indicating whether an insertion location must be specified when creating a new object in the specified to-many relationship of the receiver.
