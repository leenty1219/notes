---
title: "action(for:forKey:)"
path: /documentation/quartzcore/calayerdelegate/action(for:forkey:)
url: https://developer.apple.com/documentation/quartzcore/calayerdelegate/action(for:forkey:)
kind: method
module: Core Animation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# action(for:forKey:)

*Instance Method*

Returns the default action of the [`action(forKey:)`](../calayer/action(forkey_)~5dd0da.md) method.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
optional func action(for layer: CALayer, forKey event: String) -> (any CAAction)?
```

## Parameters

- `layer`: The layer that is the target of the action.
- `event`: The identifier of the action.

## Return Value

An object implementing the [`CAAction`](../caaction.md) protocol or `nil` if the delegate does not specify a behavior for the specified `key`.

## Discussion

A layer’s delegate that implements this method returns an action for a specified key and stops any further searches (i.e. actions for the same key in the layer’s [`actions`](../calayer/actions.md) dictionary or specified by [`defaultAction(forKey:)`](../calayer/defaultaction(forkey_)~cfecb2.md) are not returned).

The following code shows how you can create a class named `LayerDelegate` that implements [`CALayerDelegate`](../calayerdelegate.md) and sets it as a layer’s (named `sublayer`) delegate. `LayerDelegate` returns a basic animation that moves an object from left to right. The `moveSublayer()` method searches `sublayer` for an action with the key `moveRight` and, if the action is found, runs it.

```swift
let delegate = LayerDelegate()
     
lazy var sublayer: CALayer = {
    let layer = CALayer()
    layer.delegate = self.delegate
    
    return layer
}()
     
func moveSublayer() {
    guard let action = sublayer.action(forKey: "moveRight") else {
        return
    }
    
    action.run(forKey: "transform", object: sublayer, arguments: nil)
}
     
class LayerDelegate: NSObject, CALayerDelegate {
    func action(for layer: CALayer, forKey event: String) -> CAAction? {
        
        guard event == "moveRight" else {
            return nil
        }
        
        let animation = CABasicAnimation()
        animation.valueFunction = CAValueFunction(name: kCAValueFunctionTranslateX)
        animation.fromValue = 1
        animation.toValue = 300
        animation.duration = 2
        
        return animation
    }
}
```
