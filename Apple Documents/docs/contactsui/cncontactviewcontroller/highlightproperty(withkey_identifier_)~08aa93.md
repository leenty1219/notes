---
title: "highlightProperty(withKey:identifier:)"
path: /documentation/contactsui/cncontactviewcontroller/highlightproperty(withkey:identifier:)
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/highlightproperty(withkey:identifier:)
kind: method
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# highlightProperty(withKey:identifier:)

*Instance Method*

Highlights the property of the contact being displayed.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
func highlightProperty(withKey key: String, identifier: String?)
```

## Parameters

- `key`: Key of the property to highlight.
- `identifier`: `property` is a multivalue property, the value to highlight.

## Discussion

When a single value property key is specified, identifier will be ignored.
