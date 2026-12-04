---
title: "Keychains"
path: /documentation/security/keychains
url: https://developer.apple.com/documentation/security/keychains
kind: collectionGroup
module: Security
---

# Keychains

*API Collection*

Create and manage entire keychains in macOS.

## Overview

In iOS, apps have access to a single keychain (which logically encompasses the iCloud keychain). This keychain is automatically unlocked when the user unlocks the device and then locked when the device is locked. An app can access only its own keychain items, or those shared with a group to which the app belongs. It can’t manage the keychain container itself.

In macOS, however, the system supports an arbitrary number of keychains. You typically rely on the user to manage these with the Keychain Access app and work implicitly with the default keychain, much as you would in iOS. Nevertheless, the keychain services API does provide functions that you can use to manipulate keychains directly. For example, you can create and manage a keychain that is private to your app. On the other hand, robust access control mechanisms typically make this unnecessary for anything other than an app trying to replicate the keychain access utility.

## Topics

### Creation and Deletion

- [`SecKeychainCreate(_:_:_:_:_:_:)`](seckeychaincreate(____________)~c64e61.md) — Creates an empty keychain. *(deprecated)*
- [`SecKeychainDelete(_:)`](seckeychaindelete(__)~48d13d.md) — Deletes one or more keychains from the default keychain search list, and removes the keychain itself if it is a file. *(deprecated)*
- [`SecKeychain`](seckeychain.md) — An opaque type that represents a keychain.
- [`SecKeychainGetTypeID()`](seckeychaingettypeid().md) — Returns the unique identifier of the opaque type to which a keychain object belongs. *(deprecated)*

### Locking and Unlocking

- [`SecKeychainLock(_:)`](seckeychainlock(__)~dd70e8.md) — Locks a keychain. *(deprecated)*
- [`SecKeychainLockAll()`](seckeychainlockall().md) — Locks all keychains belonging to the current user. *(deprecated)*
- [`SecKeychainUnlock(_:_:_:_:)`](seckeychainunlock(________)~9ed3f4.md) — Unlocks a keychain. *(deprecated)*

### Settings

- [`SecKeychainSetSettings(_:_:)`](seckeychainsetsettings(____)~28fd62.md) — Changes the settings of a keychain. *(deprecated)*
- [`SecKeychainCopySettings(_:_:)`](seckeychaincopysettings(____)~3d88f9.md) — Obtains a keychain’s settings. *(deprecated)*
- [`SecKeychainSettings`](seckeychainsettings.md) — A structure that contains information about keychain settings.
- [`SEC_KEYCHAIN_SETTINGS_VERS1`](sec_keychain_settings_vers1.md) — Defines the keychain settings version.

### Keychain Management

- [`SecKeychainGetVersion(_:)`](seckeychaingetversion(__)~630f02.md) — Determines the version of keychain services installed on the user’s system. *(deprecated)*
- [`SecKeychainOpen(_:_:)`](seckeychainopen(____)~a2907b.md) — Opens a keychain. *(deprecated)*
- [`SecKeychainSetDefault(_:)`](seckeychainsetdefault(__)~5136b9.md) — Sets the default keychain. *(deprecated)*
- [`SecKeychainCopyDefault(_:)`](seckeychaincopydefault(__)~5d63be.md) — Retrieves a pointer to the default keychain. *(deprecated)*
- [`SecKeychainGetPath(_:_:_:)`](seckeychaingetpath(______)~f0c264.md) — Determines the path of a keychain. *(deprecated)*
- [`SecKeychainGetStatus(_:_:)`](seckeychaingetstatus(____)~14da26.md) — Retrieves status information of a keychain. *(deprecated)*
- [`SecKeychainStatus`](seckeychainstatus.md) — A value that defines the current status of a keychain.
- [SecKeychainStatus Values](seckeychainstatus-values.md) — Valid values for the keychain status type.

### Search

- [`SecKeychainSetSearchList(_:)`](seckeychainsetsearchlist(__)~19e57c.md) — Specifies the list of keychains to use in the default keychain search list. *(deprecated)*
- [`SecKeychainCopySearchList(_:)`](seckeychaincopysearchlist(__)~e39e28.md) — Retrieves a keychain search list. *(deprecated)*
- [`SecKeychainSearch`](seckeychainsearch.md) — An opaque type that contains information about a keychain search.

### User Interaction

- [`SecKeychainSetUserInteractionAllowed(_:)`](seckeychainsetuserinteractionallowed(__)~378057.md) — Enables or disables the user interface for keychain services functions that automatically display a user interface. *(deprecated)*
- [`SecKeychainGetUserInteractionAllowed(_:)`](seckeychaingetuserinteractionallowed(__)~de6a81.md) — Indicates whether keychain services functions that normally display a user interaction are allowed to do so. *(deprecated)*

### Callbacks

- [`SecKeychainAddCallback(_:_:_:)`](seckeychainaddcallback(______)~c8124c.md) — Registers your keychain event callback function. *(deprecated)*
- [`SecKeychainRemoveCallback(_:)`](seckeychainremovecallback(__)~76e483.md) — Unregisters your keychain event callback function. *(deprecated)*
- [`SecKeychainCallback`](seckeychaincallback.md) — A customized callback function that keychain services call when a keychain event has occurred. *(deprecated)*
- [`SecKeychainCallbackInfo`](seckeychaincallbackinfo.md) — Information about a keychain event that keychain services deliver to your app via a callback function.
- [`SecKeychainEvent`](seckeychainevent.md) — The list of keychain events that can trigger a callback.
- [`SecKeychainEventMask`](seckeychaineventmask.md) — Bit masks corresponding to the events that can trigger a keychain callback.

### Preference Domains

- [`SecKeychainGetPreferenceDomain(_:)`](seckeychaingetpreferencedomain(__)~8bd88a.md) — Gets the current keychain preference domain. *(deprecated)*
- [`SecKeychainSetPreferenceDomain(_:)`](seckeychainsetpreferencedomain(__)~db59ab.md) — Sets the keychain preference domain. *(deprecated)*
- [`SecKeychainCopyDomainDefault(_:_:)`](seckeychaincopydomaindefault(____)~571c9c.md) — Retrieves the default keychain from a specified preference domain. *(deprecated)*
- [`SecKeychainSetDomainDefault(_:_:)`](seckeychainsetdomaindefault(____)~95c844.md) — Sets the default keychain for a specified preference domain. *(deprecated)*
- [`SecKeychainCopyDomainSearchList(_:_:)`](seckeychaincopydomainsearchlist(____)~efff47.md) — Retrieves the keychain search list for a specified preference domain. *(deprecated)*
- [`SecKeychainSetDomainSearchList(_:_:)`](seckeychainsetdomainsearchlist(____)~7de917.md) — Sets the keychain search list for a specified preference domain. *(deprecated)*
- [`SecPreferencesDomain`](secpreferencesdomain.md) — The keychain preference domains.

### Access

- [`SecKeychainSetAccess(_:_:)`](seckeychainsetaccess(____)~a6a05f.md) — Sets the application access for a keychain. *(deprecated)*
- [`SecKeychainCopyAccess(_:_:)`](seckeychaincopyaccess(____)~9363a6.md) — Retrieves the application access of a keychain. *(deprecated)*
