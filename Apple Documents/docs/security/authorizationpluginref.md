---
title: "AuthorizationPluginRef"
path: /documentation/security/authorizationpluginref
url: https://developer.apple.com/documentation/security/authorizationpluginref
kind: typealias
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AuthorizationPluginRef

*Type Alias*

A handle passed by the plug-in to the authorization engine when the plug-in is initiated.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
typedef void * AuthorizationPluginRef;
```

## Discussion

Your [`AuthorizationPluginCreate`](authorizationplugincreate.md) function assigns this value and returns it to the authorization engine. The authorization engine passes this reference back to you in any subsequent calls to your [`MechanismCreate`](authorizationplugininterface/mechanismcreate.md) and [`PluginDestroy`](authorizationplugininterface/plugindestroy.md) functions.
