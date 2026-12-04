---
title: "animationKeys()"
path: /documentation/quartzcore/calayer/animationkeys()
url: https://developer.apple.com/documentation/quartzcore/calayer/animationkeys()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# animationKeys()

*Instance Method*

Returns an array of strings that identify the animations currently attached to the layer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func animationKeys() -> [String]?
```

## Return Value

An array of [`NSString`](../../foundation/nsstring.md) objects identifying the current animations.

## Discussion

The order of the array matches the order in which animations will be applied to the layer.

## See Also

### Layer animations

- [`add(_:forKey:)`](add(__forkey_)~cdd812.md) — Add the specified animation object to the layer’s render tree.
- [`animation(forKey:)`](animation(forkey_)~de3249.md) — Returns the animation object with the specified identifier.
- [`removeAllAnimations()`](removeallanimations().md) — Remove all animations attached to the layer.
- [`removeAnimation(forKey:)`](removeanimation(forkey_)~eb6389.md) — Remove the animation object with the specified key.
