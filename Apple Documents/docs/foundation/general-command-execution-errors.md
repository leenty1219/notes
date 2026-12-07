---
title: "NSScriptCommand—General Command Execution Errors"
path: /documentation/foundation/general-command-execution-errors
url: https://developer.apple.com/documentation/foundation/general-command-execution-errors
kind: collectionGroup
module: Foundation
---

# NSScriptCommand—General Command Execution Errors

*API Collection*

`NSScriptCommand` uses the following error codes for general command execution problems:

## Topics

### Constants

- [`NSNoScriptError`](nsnoscripterror.md) — No error.
- [`NSReceiverEvaluationScriptError`](nsreceiverevaluationscripterror.md) — The object or objects specified by the direct parameter to a command could not be found.
- [`NSKeySpecifierEvaluationScriptError`](nskeyspecifierevaluationscripterror.md) — The object or objects specified by a key (for commands that support key specifiers) could not be found.
- [`NSArgumentEvaluationScriptError`](nsargumentevaluationscripterror.md) — The object specified by an argument could not be found.
- [`NSReceiversCantHandleCommandScriptError`](nsreceiverscanthandlecommandscripterror.md) — The receivers don’t support the command sent to them.
- [`NSRequiredArgumentsMissingScriptError`](nsrequiredargumentsmissingscripterror.md) — An argument (or more than one argument) is missing.
- [`NSArgumentsWrongScriptError`](nsargumentswrongscripterror.md) — An argument (or more than one argument) is of the wrong type or is otherwise invalid.
- [`NSUnknownKeyScriptError`](nsunknownkeyscripterror.md) — An unidentified error occurred; indicates an error in the scripting support of your application.
- [`NSInternalScriptError`](nsinternalscripterror.md) — An unidentified internal error occurred; indicates an error in the scripting support of your application.
- [`NSOperationNotSupportedForKeyScriptError`](nsoperationnotsupportedforkeyscripterror.md) — The implementation of a scripting command signaled an error.
- [`NSCannotCreateScriptCommandError`](nscannotcreatescriptcommanderror.md) — Could not create the script command; an invalid or unrecognized Apple event was received.
