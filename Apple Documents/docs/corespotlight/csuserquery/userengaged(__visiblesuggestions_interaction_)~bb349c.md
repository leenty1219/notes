---
title: "userEngaged(_:visibleSuggestions:interaction:)"
path: /documentation/corespotlight/csuserquery/userengaged(_:visiblesuggestions:interaction:)
url: https://developer.apple.com/documentation/corespotlight/csuserquery/userengaged(_:visiblesuggestions:interaction:)
kind: method
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# userEngaged(_:visibleSuggestions:interaction:)

*Instance Method*

Notifies the system that someone engaged with a specific text completion in your app’s interface.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
func userEngaged(_ suggestion: CSUserQuery.Suggestion, visibleSuggestions: [CSUserQuery.Suggestion], interaction: CSUserQuery.UserInteractionKind)
```

## Parameters

- `suggestion`: The suggestion that someone chose.
- `visibleSuggestions`: The set of suggestions your app was displaying.
- `interaction`: The type of interaction with the item. Use this parameter to indicate whether the person selected the item or interacted with it in another way.

## Discussion

When someone selects or interacts with a specific text completion suggestion in your app’s UI, call this method to tell Spotlight about the interaction. Reporting this type of engagement helps Spotlight deliver better suggestions more quickly in future queries. It also improves the ranked results Spotlight delivers to your app. The system keeps all information about these interactions on the current device.

## See Also

### Improving the quality of ranked results

- [`userEngaged(_:visibleItems:interaction:)`](userengaged(__visibleitems_interaction_)~e0a3c4.md) — Notifies the system that someone engaged with a specific search result in your app’s interface.
- [`CSUserQuery.UserInteractionKind`](userinteractionkind.md) — Constants that indicate how someone engaged with search-related content.
