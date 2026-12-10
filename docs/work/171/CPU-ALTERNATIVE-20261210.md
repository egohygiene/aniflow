# CPU spatial alternative — source evaluation, December10,2026

Owner: Flow171 P3 / retained optional native quality scope. No candidate below
is installed, invoked, integrated, qualified or selected automatically.

## Current pinned Upscayl profile

At upscayl/upscayl-ncnn commit
[d02fa88e](https://github.com/upscayl/upscayl-ncnn/tree/d02fa88e078e7109fd689932453362430144014d),
[src/main.cpp](https://github.com/upscayl/upscayl-ncnn/blob/d02fa88e078e7109fd689932453362430144014d/src/main.cpp#L1193)
refuses GPU IDs below0 or outside the observed GPU count.
[src/realesrgan.cpp](https://github.com/upscayl/upscayl-ncnn/blob/d02fa88e078e7109fd689932453362430144014d/src/realesrgan.cpp#L48)
unconditionally enables Vulkan compute and selects that device. Passing-1
would not enable CPU. RIFE's distinct-1CPU support is not spatial upscaling.

## Actual CPU-capable candidate

Official xin ntao/Real-ESRGAN v0.3.0 source at
[fa4c8a03](https://github.com/xinntao/Real-ESRGAN/tree/fa4c8a03ae3dbc9ea6ed471a6ab5da94ac15c2ea)
uses PyTorch and supports an explicit CPU device in
[RealESRGANer](https://github.com/xinntao/Real-ESRGAN/blob/fa4c8a03ae3dbc9ea6ed471a6ab5da94ac15c2ea/realesrgan/utils.py#L49).
Its code license is [BSD-3-Clause](https://github.com/xinntao/Real-ESRGAN/blob/fa4c8a03ae3dbc9ea6ed471a6ab5da94ac15c2ea/LICENSE).
CPU FP32 should be selected explicitly rather than inheriting automatic CUDA
selection or half precision. The helper may download URL weights, so a retained
adapter must require exact existing approved assets and disable implicit fetch.
NCNN .param/.bin files are not the PyTorch checkpoint format.

This is a grounded candidate assessment, not a product capability or approved
backend change. A complete optional adapter remains retained work: pinned
Python/PyTorch/BasicSR runtime and transitive licenses, exact trusted checkpoint
identity/rights, finite process/resource/cost policy and offline setup, temporal
frame mapping/recovery and independently decoded output acceptance through the
existing native owner, plus actual host/quality/performance controls. It must
remain a separately selected profile, never fallback after a Vulkan invocation.
No feature is waived or closed by this evaluation; Flow171 A9/P3 retains the
unintegrated CPU profile and final native evidence. Ordinary unsigned Upscayl
workflows remain independent.
