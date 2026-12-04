---
title: "superclass"
path: /documentation/foundation/nsscriptclassdescription/superclass
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/superclass
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# superclass

*Instance Property*

Returns the class description instance for the superclass of the receiver’s class.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var superclass: NSScriptClassDescription? { get }
```

## Return Value

A class description instance that describes the superclass of the receiver’s class. Returns `nil` if the class has no superclass.

## Discussion

The instance of `NSScriptClassDescription` that describes the superclass can be in the same suite as the receiver or in a different suite.

## See Also

### Getting a Script Class Description

- [`init(for:)`](init(for_)~a03a81.md) — Returns the class description for the specified class or, if it is not scriptable, for the first superclass that is.
- [`forKey(_:)`](forkey(__)~4e3b75.md) — Returns the class description instance for the class type of the specified attribute or relationship.
