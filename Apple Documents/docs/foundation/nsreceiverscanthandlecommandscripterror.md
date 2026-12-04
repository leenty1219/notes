---
title: "NSReceiversCantHandleCommandScriptError"
path: /documentation/foundation/nsreceiverscanthandlecommandscripterror
url: https://developer.apple.com/documentation/foundation/nsreceiverscanthandlecommandscripterror
kind: var
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSReceiversCantHandleCommandScriptError

*Global Variable*

The receivers don’t support the command sent to them.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var NSReceiversCantHandleCommandScriptError: Int { get }
```

## See Also

### Constants

- [`NSNoScriptError`](nsnoscripterror.md) — No error.
- [`NSReceiverEvaluationScriptError`](nsreceiverevaluationscripterror.md) — The object or objects specified by the direct parameter to a command could not be found.
- [`NSKeySpecifierEvaluationScriptError`](nskeyspecifierevaluationscripterror.md) — The object or objects specified by a key (for commands that support key specifiers) could not be found.
- [`NSArgumentEvaluationScriptError`](nsargumentevaluationscripterror.md) — The object specified by an argument could not be found.
- [`NSRequiredArgumentsMissingScriptError`](nsrequiredargumentsmissingscripterror.md) — An argument (or more than one argument) is missing.
- [`NSArgumentsWrongScriptError`](nsargumentswrongscripterror.md) — An argument (or more than one argument) is of the wrong type or is otherwise invalid.
- [`NSUnknownKeyScriptError`](nsunknownkeyscripterror.md) — An unidentified error occurred; indicates an error in the scripting support of your application.
- [`NSInternalScriptError`](nsinternalscripterror.md) — An unidentified internal error occurred; indicates an error in the scripting support of your application.
- [`NSOperationNotSupportedForKeyScriptError`](nsoperationnotsupportedforkeyscripterror.md) — The implementation of a scripting command signaled an error.
- [`NSCannotCreateScriptCommandError`](nscannotcreatescriptcommanderror.md) — Could not create the script command; an invalid or unrecognized Apple event was received.
