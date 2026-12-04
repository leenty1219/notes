---
title: "init(commandDescription:)"
path: /documentation/foundation/nsscriptcommand/init(commanddescription:)
url: https://developer.apple.com/documentation/foundation/nsscriptcommand/init(commanddescription:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(commandDescription:)

*Initializer*

Returns an a script command object initialized from the passed command description.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(commandDescription commandDef: NSScriptCommandDescription)
```

## Parameters

- `commandDef`: A command description for the command to be created.

## Return Value

A newly initialized instance of `NSScriptCommand` or a subclass.

## Discussion

To make this command object usable, you must set its receiving objects and arguments (if any) after invoking this method.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)
- [`receiversSpecifier`](receiversspecifier.md) — Sets the object specifier to `receiversSpec` that, when evaluated, indicates the receiver or receivers of the command.
- [`arguments`](arguments.md) — Sets the arguments of the command to `args`.
