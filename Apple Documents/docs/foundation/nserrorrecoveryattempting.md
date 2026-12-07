---
title: "NSErrorRecoveryAttempting"
path: /documentation/foundation/nserrorrecoveryattempting
url: https://developer.apple.com/documentation/foundation/nserrorrecoveryattempting
kind: collectionGroup
module: Foundation
---

# NSErrorRecoveryAttempting

A set of methods that provide options to recover from an error.

## Overview

The `NSErrorRecoveryAttempting` informal protocol provides methods that allow your application to attempt to recover from an error. These methods are invoked when an `NSError` object is returned that specifies the implementing object as the error `recoveryAttempter` and the user has selected one of the error’s localized recovery options. The method invoked depends on how the error is presented to the user. If the error is presented in a document-modal sheet, [`attemptRecovery(fromError:optionIndex:delegate:didRecoverSelector:contextInfo:)`](../objectivec/nsobject-swift.class/attemptrecovery(fromerror_optionindex_delegate_didrecoverselector_contextinfo_)~be7351.md) is invoked. If the error is presented in an application-modal dialog, [`attemptRecovery(fromError:optionIndex:)`](../objectivec/nsobject-swift.class/attemptrecovery(fromerror_optionindex_)~2c1897.md) is invoked.

## Topics

### Attempting Recovery From Errors

- [`attemptRecovery(fromError:optionIndex:delegate:didRecoverSelector:contextInfo:)`](../objectivec/nsobject-swift.class/attemptrecovery(fromerror_optionindex_delegate_didrecoverselector_contextinfo_)~be7351.md) — Implemented to attempt a recovery from an error noted in a document-modal sheet.
- [`attemptRecovery(fromError:optionIndex:)`](../objectivec/nsobject-swift.class/attemptrecovery(fromerror_optionindex_)~2c1897.md) — Implemented to attempt a recovery from an error noted in an application-modal dialog.

## See Also

### Getting the Error Recovery Attempter

- [`recoveryAttempter`](nserror/recoveryattempter.md) — The object in the user info dictionary corresponding to the [`NSRecoveryAttempterErrorKey`](nsrecoveryattemptererrorkey.md) key.
