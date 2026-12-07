---
title: "shouldEnableAction(for:identifier:)"
path: /documentation/objectivec/nsobject-swift.class/shouldenableaction(for:identifier:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/shouldenableaction(for:identifier:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# shouldEnableAction(for:identifier:)

*Instance Method*

Sent to the delegate to determine whether the action should be enabled.

**Availability:** macOS

```swift
func shouldEnableAction(for person: ABPerson!, identifier: String!) -> Bool
```

## Parameters

- `person`: The person on which the action will be taken.
- `identifier`: The unique identifier of the selected value.

## Return Value

[`YES`](../yes.md) if the action is applicable; otherwise, [`NO`](../no.md).

## Discussion

If the property returned by [`actionProperty()`](actionproperty().md) is a multivalue property, `identifier` contains the unique identifier of the value selected.
