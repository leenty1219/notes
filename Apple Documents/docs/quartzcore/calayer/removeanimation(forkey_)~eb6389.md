---
title: "removeAnimation(forKey:)"
path: /documentation/quartzcore/calayer/removeanimation(forkey:)
url: https://developer.apple.com/documentation/quartzcore/calayer/removeanimation(forkey:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# removeAnimation(forKey:)

*Instance Method*

Remove the animation object with the specified key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func removeAnimation(forKey key: String)
```

## Parameters

- `key`: The identifier of the animation to remove.

## See Also

### Layer animations

- [`add(_:forKey:)`](add(__forkey_)~cdd812.md) — Add the specified animation object to the layer’s render tree.
- [`animation(forKey:)`](animation(forkey_)~de3249.md) — Returns the animation object with the specified identifier.
- [`removeAllAnimations()`](removeallanimations().md) — Remove all animations attached to the layer.
- [`animationKeys()`](animationkeys().md) — Returns an array of strings that identify the animations currently attached to the layer.
