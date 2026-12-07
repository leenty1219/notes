---
title: "CFPreferencesSetMultiple(_:_:_:_:_:)"
path: /documentation/corefoundation/cfpreferencessetmultiple(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencessetmultiple(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPreferencesSetMultiple(_:_:_:_:_:)

*Function*

Convenience function that allows you to set and remove multiple preference values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPreferencesSetMultiple(_ keysToSet: CFDictionary?, _ keysToRemove: CFArray?, _ applicationID: CFString, _ userName: CFString, _ hostName: CFString)
```

## Parameters

- `keysToSet`: A dictionary containing the key/value pairs for the preferences  to set.
- `keysToRemove`: An array containing a list of keys to remove.
- `applicationID`: The ID of the application whose preferences you wish to modify. Takes the form of a Java package name, `com.foosoft`.
- `userName`: [`kCFPreferencesCurrentUser`](kcfpreferencescurrentuser.md) to modify the current user’s preferences, otherwise [`kCFPreferencesAnyUser`](kcfpreferencesanyuser.md) to modify the preferences of all users.
- `hostName`: [`kCFPreferencesCurrentHost`](kcfpreferencescurrenthost.md) to modify the preferences of the current host, otherwise [`kCFPreferencesAnyHost`](kcfpreferencesanyhost.md) to modify the preferences of all hosts.

## Discussion

Behavior is undefined if a key is in both `keysToSet` and `keysToRemove`

## See Also

### Setting Preference Values

- [`CFPreferencesSetAppValue(_:_:_:)`](cfpreferencessetappvalue(______)~4af305.md) — Adds, modifies, or removes a preference.
- [`CFPreferencesSetValue(_:_:_:_:_:)`](cfpreferencessetvalue(__________)~aad7b7.md) — Adds, modifies, or removes a preference value for the specified domain.
