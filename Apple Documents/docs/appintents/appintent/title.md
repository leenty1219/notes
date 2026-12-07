---
title: "title"
path: /documentation/appintents/appintent/title
url: https://developer.apple.com/documentation/appintents/appintent/title
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# title

*Type Property*

A short, localized, human-readable string that conveys the app intent’s action.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static var title: LocalizedStringResource { get }
```

## Mentioned in

- [Responding to the Action button on Apple Watch Ultra](../actionbuttonarticle.md)
- [Creating your first app intent](../creating-your-first-app-intent.md)

## Discussion

Specify title strings using a verb followed by a noun in title case. For example, an action to open an album might have the title “Open Album”. If the app intent conforms to a schema, the schema provides this value.

## Default Implementations

### AppIntent Implementations

- [`title`](title-4a26m.md) — A short, localized, human-readable string that conveys the app intent’s action.

## See Also

### Configuring the metadata

- [`description`](description.md) — A localized string that describes what the app intent does.
- [`isDiscoverable`](isdiscoverable.md) — A Boolean value that indicates whether system features can discover this app intent.
