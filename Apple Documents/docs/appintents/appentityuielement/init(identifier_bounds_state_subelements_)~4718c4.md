---
title: "init(identifier:bounds:state:subelements:)"
path: /documentation/appintents/appentityuielement/init(identifier:bounds:state:subelements:)
url: https://developer.apple.com/documentation/appintents/appentityuielement/init(identifier:bounds:state:subelements:)
kind: init
module: App Intents
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+"
---

# init(identifier:bounds:state:subelements:)

*Initializer*

Creates a wrapper object that combines an app entity with additional information to make it discoverable by Apple Intelligence and Siri.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+

```swift
init(identifier: EntityIdentifier, bounds: CGRect, state: AppEntityUIElement.State = .init(), subelements: [AppEntityUIElement] = [])
```

## Parameters

- `identifier`: The identifier of an app entity that describes the content of a UI element.
- `bounds`: The UI element’s bounds in the local coordinate space of the entity provider’s associated custom view.
- `state`: The object that indicates whether the UI element is selected.
- `subelements`: An array of UI elements that represent a group of UI elements.
