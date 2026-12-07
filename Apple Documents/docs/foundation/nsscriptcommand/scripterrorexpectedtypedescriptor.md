---
title: "scriptErrorExpectedTypeDescriptor"
path: /documentation/foundation/nsscriptcommand/scripterrorexpectedtypedescriptor
url: https://developer.apple.com/documentation/foundation/nsscriptcommand/scripterrorexpectedtypedescriptor
kind: property
module: Foundation
platforms: "macOS 10.5+"
---

# scriptErrorExpectedTypeDescriptor

*Instance Property*

Sets a descriptor for the expected type that will be put in the reply Apple event if the sender requested a reply, execution of the receiver completes, and an error number was set.

**Availability:** macOS 10.5+

```swift
var scriptErrorExpectedTypeDescriptor: NSAppleEventDescriptor? { get set }
```

## Parameters

- `errorExpectedTypeDescriptor`: A descriptor that specifies a type.

## See Also

### Handling script execution errors

- [`scriptErrorNumber`](scripterrornumber.md) — Sets a script error number that is associated with the execution of the command and is returned in the reply Apple event, if a reply was requested by the sender.
- [`scriptErrorOffendingObjectDescriptor`](scripterroroffendingobjectdescriptor.md) — Sets a descriptor for an object that will be put in the reply Apple event if the sender requested a reply, execution of the receiver completes, and an error number was set.
- [`scriptErrorString`](scripterrorstring.md) — Sets a script error string that is associated with execution of the command.
