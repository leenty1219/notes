---
title: "shortcutAvailability"
path: /documentation/foundation/nsuseractivity/shortcutavailability
url: https://developer.apple.com/documentation/foundation/nsuseractivity/shortcutavailability
kind: property
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# shortcutAvailability

*Instance Property*

A set of defined contexts in which an intent or activity might be relevant to a user.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
var shortcutAvailability: INShortcutAvailabilityOptions { get set }
```

## Discussion

When you donate an activity, include a set of relevant [`INShortcutAvailabilityOptions`](../../intents/inshortcutavailabilityoptions.md) to describe appropriate categories for offering a shortcut to the activity.

If none of the availability options apply to your intent, use the empty set. The empty set is the default value for this property.

> **Note**
>
>  To access the `suggestedInvocationPhrase` property, import the Intents framework.

## See Also

### Providing SiriKit with activity details

- [`interaction`](interaction.md) — The SiriKit interaction object to use when configuring your app.
- [`suggestedInvocationPhrase`](suggestedinvocationphrase.md) — A phrase suggested to the user when they create a shortcut.
