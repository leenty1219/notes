---
title: "init(descriptor:)"
path: /documentation/foundation/nsscriptobjectspecifier/init(descriptor:)
url: https://developer.apple.com/documentation/foundation/nsscriptobjectspecifier/init(descriptor:)
kind: init
module: Foundation
platforms: "macOS 10.5+"
---

# init(descriptor:)

*Initializer*

Returns a new object specifier for an Apple event descriptor.

**Availability:** macOS 10.5+

```swift
init?(descriptor: NSAppleEventDescriptor)
```

## Parameters

- `descriptor`: An Apple event descriptor. The descriptor must have the type `typeObjectSpecifier`.

## Return Value

An object specifier, or `nil` if an error occurs.

## Discussion

If `objectSpecifierWithDescriptor:` is invoked and fails during the execution of a script command, information about the error that caused the failure is recorded in `[NSScriptCommand currentCommand]`.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)
