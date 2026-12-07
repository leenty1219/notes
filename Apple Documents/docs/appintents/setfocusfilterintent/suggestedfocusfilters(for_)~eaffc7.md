---
title: "suggestedFocusFilters(for:)"
path: /documentation/appintents/setfocusfilterintent/suggestedfocusfilters(for:)
url: https://developer.apple.com/documentation/appintents/setfocusfilterintent/suggestedfocusfilters(for:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# suggestedFocusFilters(for:)

*Type Method*

You can implement this method to return a list of suggested focus configurations. This is useful when the suggested focus configurations are different from the configuration when the focus is turned off.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func suggestedFocusFilters(for context: FocusFilterSuggestionContext) async -> [Self]
```

## Parameters

- `context`: The focus configuration context which the suggested configurations could be determined from.

## Return Value

A list of suggested focus configurations where the first one is the most suggested configuration. Returns an empty array if there is no suggested focus configurations. The system will use the default value per parameters in this case.

## Default Implementations

### SetFocusFilterIntent Implementations

- [`suggestedFocusFilters(for:)`](suggestedfocusfilters(for_)-3d5tv~7f1f77.md) — You can implement this method to return a list of suggested focus configurations. This is useful when the suggested focus configurations are different from the configuration when the focus is turned off.

## See Also

### Getting the current app configuration

- [`current`](current.md)
