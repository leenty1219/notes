---
title: "actions"
path: /documentation/quartzcore/calayer/actions
url: https://developer.apple.com/documentation/quartzcore/calayer/actions
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# actions

*Instance Property*

A dictionary containing layer actions.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var actions: [String : any CAAction]? { get set }
```

## Discussion

The default value of this property is `nil`. You can use this dictionary to store custom actions for your layer. The contents of this dictionary searched as part of the standard implementation of the [`action(forKey:)`](action(forkey_)~5dd0da.md) method.

## See Also

### Getting the layer’s actions

- [`action(forKey:)`](action(forkey_)~5dd0da.md) — Returns the action object assigned to the specified key.
- [`defaultAction(forKey:)`](defaultaction(forkey_)~cfecb2.md) — Returns the default action for the current class.
