---
title: "CFPreferencesSetAppValue(_:_:_:)"
path: /documentation/corefoundation/cfpreferencessetappvalue(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencessetappvalue(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPreferencesSetAppValue(_:_:_:)

*Function*

Adds, modifies, or removes a preference.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPreferencesSetAppValue(_ key: CFString, _ value: CFPropertyList?, _ applicationID: CFString)
```

## Parameters

- `key`: The preference key whose value you wish to set.
- `value`: The value to set for the specified `key` and application. Pass `NULL` to remove the specified key from the application’s preferences.
- `applicationID`: The ID of the application whose preferences you wish to create or modify, typically [`kCFPreferencesCurrentApplication`](kcfpreferencescurrentapplication.md). Do not pass `NULL` or [`kCFPreferencesAnyApplication`](kcfpreferencesanyapplication.md). Takes the form of a Java package name, `com.foosoft`.

## Discussion

New preference values are stored in the standard application preference location, `~/Library/Preferences/`. When called with [`kCFPreferencesCurrentApplication`](kcfpreferencescurrentapplication.md), modifications are performed in the preference domain “Current User, Current Application, Any Host.” If you need to create preferences in some other domain, use the low-level function [`CFPreferencesSetValue(_:_:_:_:_:)`](cfpreferencessetvalue(__________)~aad7b7.md).

You must call the [`CFPreferencesAppSynchronize(_:)`](cfpreferencesappsynchronize(__)~00af6e.md) function in order for your changes to be saved to permanent storage.

## See Also

### Setting Preference Values

- [`CFPreferencesSetMultiple(_:_:_:_:_:)`](cfpreferencessetmultiple(__________)~caf88e.md) — Convenience function that allows you to set and remove multiple preference values.
- [`CFPreferencesSetValue(_:_:_:_:_:)`](cfpreferencessetvalue(__________)~aad7b7.md) — Adds, modifies, or removes a preference value for the specified domain.
