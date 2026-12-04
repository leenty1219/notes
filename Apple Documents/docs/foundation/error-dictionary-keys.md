---
title: "Error Dictionary Keys"
path: /documentation/foundation/error-dictionary-keys
url: https://developer.apple.com/documentation/foundation/error-dictionary-keys
kind: collectionGroup
module: Foundation
---

# Error Dictionary Keys

*API Collection*

If the result of [`init(contentsOf:error:)`](nsapplescript/init(contentsof_error_)~0232a1.md), [`compileAndReturnError(_:)`](nsapplescript/compileandreturnerror(__)~389d56.md), [`executeAndReturnError(_:)`](nsapplescript/executeandreturnerror(__)~a8e90e.md), or [`executeAppleEvent(_:error:)`](nsapplescript/executeappleevent(__error_)~f73f8d.md), signals failure (`nil`, [`false`](../swift/false.md), `nil`, or `nil`, respectively), a pointer to an autoreleased dictionary is put at the location pointed to by the error parameter. The error info dictionary may contain entries that use any combination of the following keys, including no entries at all.

## Topics

### Constants

- [`errorMessage`](nsapplescript/errormessage.md) — An `NSString` that supplies a detailed description of the error condition.
- [`errorNumber`](nsapplescript/errornumber.md) — An `NSNumber` that specifies the error number.
- [`errorAppName`](nsapplescript/errorappname.md) — An `NSString` that specifies the name of the application that generated the error.
- [`errorBriefMessage`](nsapplescript/errorbriefmessage.md) — An `NSString` that provides a brief description of the error.
- [`errorRange`](nsapplescript/errorrange.md) — An `NSValue` that specifies a range.
