import './singularity-plugin-sdk.js';
import './singularity-plugin-canvas2d.js';
import './singularity-plugin-ui.js';

export const {
  h,
  Fragment,
  createSignal,
  UI,
  HudCanvas2D,
  CanvasGradient,
  Kernel,
  ShdlEncoder,
  SpsfEncoder,
  encodeShfeFrame,
} = globalThis.SingularitySDK;
