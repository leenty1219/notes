---
title: "isSceneCaptured"
path: /documentation/swiftui/environmentvalues/isscenecaptured
url: https://developer.apple.com/documentation/swiftui/environmentvalues/isscenecaptured
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS 1.0+"
---

# isSceneCaptured

*Instance Property*

The current capture state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS 1.0+

```swift
var isSceneCaptured: Bool { get set }
```

## Discussion

Use this value to determine whether the scene is actively being cloned to another destination (like during AirPlay) or is being mirrored or recorded.

Your app can respond to changes in this value to take appropriate action, like obscuring content.

## See Also

### Redacting private content

- [Designing your app for the Always On state](../../watchos-apps/designing-your-app-for-the-always-on-state.md) — Customize your watchOS app’s user interface for continuous display.
- [Protecting sensitive content when screen sharing and remote control are active](../protecting-sensitive-content-when-screen-sharing.md) — Detect active screen capture sessions and respond appropriately to protect sensitive content in your app.
- [`privacySensitive(_:)`](../view/privacysensitive(__)~38dc3f.md) — Marks the view as containing sensitive, private user data.
- [`redacted(reason:)`](../view/redacted(reason_)~894482.md) — Adds a reason to apply a redaction to this view hierarchy.
- [`unredacted()`](../view/unredacted().md) — Removes any reason to apply a redaction to this view hierarchy.
- [`redactionReasons`](redactionreasons.md) — The current redaction reasons applied to the view hierarchy.
- [`RedactionReasons`](../redactionreasons.md) — The reasons to apply a redaction to data displayed on screen.
