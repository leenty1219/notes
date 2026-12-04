---
title: "CFPreferencesAppValueIsForced(_:_:)"
path: /documentation/corefoundation/cfpreferencesappvalueisforced(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencesappvalueisforced(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPreferencesAppValueIsForced(_:_:)

*Function*

Determines whether or not a given key has been imposed on the user.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPreferencesAppValueIsForced(_ key: CFString, _ applicationID: CFString) -> Bool
```

## Parameters

- `key`: The key you are querying.
- `applicationID`: The application’s ID, typically [`kCFPreferencesCurrentApplication`](kcfpreferencescurrentapplication.md). Do not pass `NULL` or [`kCFPreferencesAnyApplication`](kcfpreferencesanyapplication.md). Takes the form of a Java package name, `com.foosoft`.

## Return Value

`true` if value of the key cannot be changed by the user, otherwise `false`.

## Discussion

In cases where machines and/or users are under some kind of management, you should use this function to determine whether or not to disable UI elements corresponding to those preference keys.

## See Also

### Miscellaneous Functions

- [`CFPreferencesCopyApplicationList(_:_:)`](cfpreferencescopyapplicationlist(____)~dad2d1.md) — Constructs and returns the list of all applications that have preferences in the scope of the specified user and host. *(deprecated)*
