---
title: "assessmentWithDate:answers:"
path: /documentation/healthkit/hkphq9assessment/assessmentwithdate:answers:
url: https://developer.apple.com/documentation/healthkit/hkphq9assessment/assessmentwithdate:answers:
kind: method
module: HealthKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# assessmentWithDate:answers:

*Type Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```occ
+ (instancetype) assessmentWithDate:(NSDate *) date answers:(NSArray<NSNumber *> *) answers;
```

## Discussion

Creates a new PHQ-9 sample. There must be exactly 9 elements in answers, each answer must be of type `HKPHQ9AssessmentAnswer`. Question #9 is considered optional. If the user does not answer #9, use `HKPHQ9AssessmentAnswerPreferNotToAnswer`
