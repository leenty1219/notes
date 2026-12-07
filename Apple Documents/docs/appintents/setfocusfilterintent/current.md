---
title: "current"
path: /documentation/appintents/setfocusfilterintent/current
url: https://developer.apple.com/documentation/appintents/setfocusfilterintent/current
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# current

*Type Property*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static var current: Self { get async throws }
```

## See Also

### Getting the current app configuration

- [`suggestedFocusFilters(for:)`](suggestedfocusfilters(for_)~eaffc7.md) — You can implement this method to return a list of suggested focus configurations. This is useful when the suggested focus configurations are different from the configuration when the focus is turned off.
