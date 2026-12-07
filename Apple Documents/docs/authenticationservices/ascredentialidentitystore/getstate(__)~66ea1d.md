---
title: "getState(_:)"
path: /documentation/authenticationservices/ascredentialidentitystore/getstate(_:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore/getstate(_:)
kind: method
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# getState(_:)

*Instance Method*

Gets the state of the credential identity store.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func getState(_ completion: @escaping @Sendable (ASCredentialIdentityStoreState) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func state() async -> ASCredentialIdentityStoreState
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `completion`: A block the method calls to return the current identity store state.

## Discussion

Call this method to find out the current state of the store before attempting to call other store methods. Examine the [`ASCredentialIdentityStoreState`](../ascredentialidentitystorestate.md) value passed to your completion handler to find out whether the store is enabled and whether it supports incremental updates.

## See Also

### Checking the state of the store

- [`ASCredentialIdentityStoreState`](../ascredentialidentitystorestate.md) — A representation of the state of a credential identity store.
