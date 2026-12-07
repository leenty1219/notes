---
title: "attemptRecovery(fromError:optionIndex:)"
path: /documentation/objectivec/nsobject-swift.class/attemptrecovery(fromerror:optionindex:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/attemptrecovery(fromerror:optionindex:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# attemptRecovery(fromError:optionIndex:)

*Instance Method*

Implemented to attempt a recovery from an error noted in an application-modal dialog.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func attemptRecovery(fromError error: any Error, optionIndex recoveryOptionIndex: Int) -> Bool
```

## Parameters

- `error`: An [`NSError`](../../foundation/nserror.md) object that describes the error, including error recovery options.
- `recoveryOptionIndex`: The index of the user selected recovery option in `error`’s localized recovery array.

## Return Value

[`YES`](../yes.md) if the error recovery was completed successfully, [`NO`](../no.md) otherwise.

## Discussion

Invoked when an error alert is been presented to the user in an application-modal dialog, and the user has selected an error recovery option specified by `error`.
