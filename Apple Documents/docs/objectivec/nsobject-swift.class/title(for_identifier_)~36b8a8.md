---
title: "title(for:identifier:)"
path: /documentation/objectivec/nsobject-swift.class/title(for:identifier:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/title(for:identifier:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# title(for:identifier:)

*Instance Method*

Sent to the delegate to request the title of the menu item for the action.

**Availability:** macOS

```swift
func title(for person: ABPerson!, identifier: String!) -> String!
```

## Parameters

- `person`: The person on which the action will be taken.
- `identifier`: The unique identifier of the value for which the menu item will be displayed.

## Return Value

The title of the menu item for the action.

## Discussion

If the property returned by [`actionProperty()`](actionproperty().md) is a multivalue property, `identifier` contains the unique identifier of the value selected.
