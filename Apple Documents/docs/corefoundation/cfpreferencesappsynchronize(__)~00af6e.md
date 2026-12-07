---
title: "CFPreferencesAppSynchronize(_:)"
path: /documentation/corefoundation/cfpreferencesappsynchronize(_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencesappsynchronize(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPreferencesAppSynchronize(_:)

*Function*

Writes to permanent storage all pending changes to the preference data for the application, and reads the latest preference data from permanent storage.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPreferencesAppSynchronize(_ applicationID: CFString) -> Bool
```

## Parameters

- `applicationID`: The ID of the application whose preferences to write to storage, typically [`kCFPreferencesCurrentApplication`](kcfpreferencescurrentapplication.md). Do not pass `NULL` or [`kCFPreferencesAnyApplication`](kcfpreferencesanyapplication.md). Takes the form of a Java package name, `com.foosoft`.

## Return Value

`true` if synchronization was successful, otherwise `false`.

## Discussion

Calling the function [`CFPreferencesSetAppValue(_:_:_:)`](cfpreferencessetappvalue(______)~4af305.md) is not in itself sufficient for storing preferences. The [`CFPreferencesAppSynchronize(_:)`](cfpreferencesappsynchronize(__)~00af6e.md) function writes to permanent storage all pending preference changes for the application. Typically you would call this function after multiple calls to [`CFPreferencesSetAppValue(_:_:_:)`](cfpreferencessetappvalue(______)~4af305.md). Conversely, preference data is cached after it is first read. Changes made externally are not automatically incorporated. The [`CFPreferencesAppSynchronize(_:)`](cfpreferencesappsynchronize(__)~00af6e.md) function reads the latest preferences from permanent storage.

## See Also

### Synchronizing Preferences

- [`CFPreferencesSynchronize(_:_:_:)`](cfpreferencessynchronize(______)~7826a8.md) — For the specified domain, writes all pending changes to preference data to permanent storage, and reads latest preference data from permanent storage.
