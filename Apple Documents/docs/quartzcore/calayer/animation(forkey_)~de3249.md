---
title: "animation(forKey:)"
path: /documentation/quartzcore/calayer/animation(forkey:)
url: https://developer.apple.com/documentation/quartzcore/calayer/animation(forkey:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# animation(forKey:)

*Instance Method*

Returns the animation object with the specified identifier.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func animation(forKey key: String) -> CAAnimation?
```

## Parameters

- `key`: A string that specifies the identifier of the animation. This string corresponds to the identifier string you passed to the [`add(_:forKey:)`](add(__forkey_)~cdd812.md) method.

## Return Value

The animation object matching the identifier, or `nil` if no such animation exists.

## Discussion

Use this method to retrieve only animation objects already associated with a layer. Modifying any properties of the returned object results in undefined behavior.

## See Also

### Layer animations

- [`add(_:forKey:)`](add(__forkey_)~cdd812.md) — Add the specified animation object to the layer’s render tree.
- [`removeAllAnimations()`](removeallanimations().md) — Remove all animations attached to the layer.
- [`removeAnimation(forKey:)`](removeanimation(forkey_)~eb6389.md) — Remove the animation object with the specified key.
- [`animationKeys()`](animationkeys().md) — Returns an array of strings that identify the animations currently attached to the layer.
