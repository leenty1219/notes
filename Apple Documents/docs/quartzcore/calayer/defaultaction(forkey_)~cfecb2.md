---
title: "defaultAction(forKey:)"
path: /documentation/quartzcore/calayer/defaultaction(forkey:)
url: https://developer.apple.com/documentation/quartzcore/calayer/defaultaction(forkey:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# defaultAction(forKey:)

*Type Method*

Returns the default action for the current class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func defaultAction(forKey event: String) -> (any CAAction)?
```

## Parameters

- `event`: The identifier of the action.

## Return Value

Returns a suitable action object for the given key or `nil` of no action object was associated with that key.

## Discussion

Classes that want to provide default actions can override this method and use it to return those actions.

## See Also

### Getting the layer’s actions

- [`action(forKey:)`](action(forkey_)~5dd0da.md) — Returns the action object assigned to the specified key.
- [`actions`](actions.md) — A dictionary containing layer actions.
