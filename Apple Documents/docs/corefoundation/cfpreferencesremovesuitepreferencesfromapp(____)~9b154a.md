---
title: "CFPreferencesRemoveSuitePreferencesFromApp(_:_:)"
path: /documentation/corefoundation/cfpreferencesremovesuitepreferencesfromapp(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencesremovesuitepreferencesfromapp(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPreferencesRemoveSuitePreferencesFromApp(_:_:)

*Function*

Removes suite preferences from an application’s search chain.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPreferencesRemoveSuitePreferencesFromApp(_ applicationID: CFString, _ suiteID: CFString)
```

## Parameters

- `applicationID`: The ID of the application from which to remove suite preferences, typically [`kCFPreferencesCurrentApplication`](kcfpreferencescurrentapplication.md). Do not pass `NULL` or [`kCFPreferencesAnyApplication`](kcfpreferencesanyapplication.md). Takes the form of a Java package name, `com.foosoft`.
- `suiteID`: The ID of the application suite preferences to remove. Takes the form of a Java package name, `com.foosoft`.

## See Also

### Adding and Removing Suite Preferences

- [`CFPreferencesAddSuitePreferencesToApp(_:_:)`](cfpreferencesaddsuitepreferencestoapp(____)~d1cd0d.md) — Adds suite preferences to an application’s preference search chain.
