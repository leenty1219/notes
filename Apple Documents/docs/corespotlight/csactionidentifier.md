---
title: "CSActionIdentifier"
path: /documentation/corespotlight/csactionidentifier
url: https://developer.apple.com/documentation/corespotlight/csactionidentifier
kind: var
module: Core Spotlight
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+"
---

# CSActionIdentifier

*Global Variable*

A key that specifies the action’s identifier in a user activity.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+

```swift
let CSActionIdentifier: String
```

## Discussion

When the user selects a custom action on an indexed item, the system launches your app and invokes [`application(_:continue:restorationHandler:)`](../uikit/uiapplicationdelegate/application(__continue_restorationhandler_)~3eebdc.md). The `userInfo` dictionary of the specified [`NSUserActivity`](../foundation/nsuseractivity.md) includes the corresponding `Info.plist` using this key.

## See Also

### Describing supporting actions

- [`actionIdentifiers`](cssearchableitemattributeset/actionidentifiers.md) — The identifiers that specify custom actions the app supports for the item.
- [`supportsNavigation`](cssearchableitemattributeset/supportsnavigation.md) — A value that indicates whether the item contains information sufficient to provide navigation to the location it represents.
- [`supportsPhoneCall`](cssearchableitemattributeset/supportsphonecall.md) — A value that indicates whether the item contains information sufficient to allow a phone call to a number associated with the item.
- [`sharedItemContentType`](cssearchableitemattributeset/shareditemcontenttype.md) — The file type of the item to enable the user to share items from Spotlight.
