---
title: "BGContinuedProcessingTaskRequestResourcesDefault"
path: /documentation/backgroundtasks/bgcontinuedprocessingtaskrequestresources/bgcontinuedprocessingtaskrequestresourcesdefault
url: https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtaskrequestresources/bgcontinuedprocessingtaskrequestresourcesdefault
kind: case
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+"
---

# BGContinuedProcessingTaskRequestResourcesDefault

*Enumeration Case*

An option for a task with no additional required system resources.

**Availability:** iOS 26.0+, iPadOS 26.0+

```occ
BGContinuedProcessingTaskRequestResourcesDefault
```

## Discussion

Unless informed otherwise, the scheduler assumes the default resources, allowing background CPU and network access.

## See Also

### Identiying a resource

- [`gpu`](../bgcontinuedprocessingtaskrequest/resources/gpu.md) — An option that indicates a long-running task requires the GPU.
