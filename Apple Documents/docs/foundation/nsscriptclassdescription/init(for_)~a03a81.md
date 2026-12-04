---
title: "init(for:)"
path: /documentation/foundation/nsscriptclassdescription/init(for:)
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/init(for:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(for:)

*Initializer*

Returns the class description for the specified class or, if it is not scriptable, for the first superclass that is.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init?(for aClass: AnyClass)
```

## Parameters

- `aClass`: The class whose description is needed.

## Return Value

The class description for the class specified by `aClass` or, if that class isn’t scriptable, for the class description for the first superclass that is. Returns `nil` if it doesn’t find a scriptable class.

## See Also

### Getting a Script Class Description

- [`forKey(_:)`](forkey(__)~4e3b75.md) — Returns the class description instance for the class type of the specified attribute or relationship.
- [`superclass`](superclass.md) — Returns the class description instance for the superclass of the receiver’s class.
