---
title: "didLoadNotification"
path: /documentation/foundation/bundle/didloadnotification
url: https://developer.apple.com/documentation/foundation/bundle/didloadnotification
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# didLoadNotification

*Type Property*

A notification that lets observers know when classes are dynamically loaded.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class let didLoadNotification: NSNotification.Name
```

## Discussion

When a request is made to a bundle for a class ([`classNamed(_:)`](classnamed(__)~370108.md) or [`principalClass`](principalclass.md)), the bundle dynamically loads the executable code file that contains the class implementation and all other class definitions contained in the file. After the module is loaded, the bundle posts the [`didLoadNotification`](didloadnotification.md).

The notification object is the [`Bundle`](../bundle.md) instance that dynamically loads classes. The `userInfo` dictionary contains an [`NSLoadedClasses`](../nsloadedclasses.md) key.

In a typical use of this notification, an object might want to enumerate the `userInfo` array to check if each loaded class conformed to a certain protocol (say, an protocol for a plug-and-play tool set); if a class does conform, the object would create an instance of that class and add the instance to another [`NSArray`](../nsarray.md) object.

## See Also

### Getting classes from a bundle

- [`classNamed(_:)`](classnamed(__)~370108.md) — Returns the `Class` object for the specified name.
- [`principalClass`](principalclass.md) — The bundle’s principal class.
- [`NSLoadedClasses`](../nsloadedclasses.md) — A constant used as a key for the `userInfo` dictionary of a [`didLoadNotification`](didloadnotification.md) notification that corresponds to an array of names of each class that was loaded.
- [`Bundle.DidLoadMessage`](didloadmessage.md) — A message a bundle sends when it dynamically loads a class.
