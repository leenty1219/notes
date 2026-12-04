---
title: "register(_:for:)"
path: /documentation/foundation/nsclassdescription/register(_:for:)
url: https://developer.apple.com/documentation/foundation/nsclassdescription/register(_:for:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# register(_:for:)

*Type Method*

Registers an `NSClassDescription` object for a given class in the `NSClassDescription` cache.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func register(_ description: NSClassDescription, for aClass: AnyClass)
```

## Parameters

- `description`: The class description to register.
- `aClass`: The class for which to register `description`.

## Discussion

You should rarely need to directly invoke this method.

## See Also

### Working with class descriptions

- [`init(for:)`](init(for_)~a03a81.md) — Returns the class description for a given class.
- [`invalidateClassDescriptionCache()`](invalidateclassdescriptioncache().md) — Removes all `NSClassDescription` objects from the cache.
