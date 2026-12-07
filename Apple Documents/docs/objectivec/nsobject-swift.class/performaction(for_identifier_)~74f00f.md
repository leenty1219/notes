---
title: "performAction(for:identifier:)"
path: /documentation/objectivec/nsobject-swift.class/performaction(for:identifier:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/performaction(for:identifier:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# performAction(for:identifier:)

*Instance Method*

Sent to the delegate to perform the action.

**Availability:** macOS

```swift
func performAction(for person: ABPerson!, identifier: String!)
```

## Parameters

- `person`: The person on which the action will be taken.
- `identifier`: The unique identifier of the selected value.

## Discussion

If the property returned by [`actionProperty()`](actionproperty().md) is a multivalue property, `identifier` contains the unique identifier of the value selected. The person being displayed in the Address Book application’s card view when the rollover menu is accesses is passed as `person`.
