import { motion, AnimatePresence, Variants } from "framer-motion";
import { useIslandStore } from "../../store/islandStore";
import { tauriApi } from "../../services/tauriApi";
import { useEffect } from "react";

const containerVariants: Variants = {
  collapsed: {
    width: 160,
    height: 60,
    borderRadius: 30,
    transition: { type: "spring" as const, stiffness: 600, damping: 40, mass: 0.8 },
  },
  split: {
    width: 160,
    height: 60,
    borderRadius: 30,
    transition: { type: "spring" as const, stiffness: 600, damping: 40, mass: 0.8 },
  },
};

const leftButtonVariants: Variants = {
  collapsed: {
    scale: 0,
    opacity: 0,
    x: 0,
  },
  split: {
    scale: 1,
    opacity: 1,
    x: -38,
    transition: { type: "spring" as const, stiffness: 700, damping: 35, mass: 0.6 },
  },
};

const rightButtonVariants: Variants = {
  collapsed: {
    scale: 0,
    opacity: 0,
    x: 0,
  },
  split: {
    scale: 1,
    opacity: 1,
    x: 38,
    transition: { type: "spring" as const, stiffness: 700, damping: 35, mass: 0.6 },
  },
};

export function Island() {
  const {
    state,
    isTranslating,
    appearance,
    setSplit,
    setCollapsed,
    translateClipboard,
    loadAppearance,
  } = useIslandStore();

  useEffect(() => {
    loadAppearance();
  }, [loadAppearance]);

  const handleMouseEnter = () => {
    if (state === "collapsed") {
      setSplit();
    }
  };

  const handleMouseLeave = () => {
    if (state === "split") {
      setCollapsed();
    }
  };

  const handleTranslateClick = () => {
    translateClipboard();
  };

  const handleScreenshotClick = async () => {
    try {
      await tauriApi.takeScreenshot();
    } catch (e) {
      console.error("Failed to take screenshot:", e);
    }
  };

  const hexToRgb = (hex: string) => {
    const result = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex);
    return result
      ? {
          r: parseInt(result[1], 16),
          g: parseInt(result[2], 16),
          b: parseInt(result[3], 16),
        }
      : { r: 0, g: 0, b: 0 };
  };

  const getBackgroundStyle = (): React.CSSProperties => {
    const alpha = appearance.opacity / 100;
    if (appearance.background_type === "image" && appearance.background_image) {
      return {
        backgroundImage: `url(${appearance.background_image})`,
        backgroundSize: "cover",
        backgroundPosition: "center",
        opacity: alpha,
      };
    }
    const { r, g, b } = hexToRgb(appearance.background_color);
    return { background: `rgba(${r}, ${g}, ${b}, ${alpha})` };
  };

  const getButtonBackgroundStyle = (): React.CSSProperties => {
    if (appearance.background_type === "image") {
      return {
        background: "rgba(255, 255, 255, 0.15)",
        backdropFilter: "blur(20px) saturate(180%)",
        WebkitBackdropFilter: "blur(20px) saturate(180%)",
        border: "1px solid rgba(255, 255, 255, 0.2)",
      };
    }
    return getBackgroundStyle();
  };

  return (
    <div className="fixed inset-0 flex items-center justify-center bg-transparent pointer-events-none">
      <div
        className="relative flex items-center pointer-events-auto"
        onMouseEnter={handleMouseEnter}
        onMouseLeave={handleMouseLeave}
      >
        <AnimatePresence>
          <motion.div
            key="capsule"
            className="relative backdrop-blur-xl overflow-hidden flex items-center justify-center cursor-move"
            style={getBackgroundStyle()}
            variants={containerVariants}
            initial="collapsed"
            animate={state}
            data-tauri-drag-region
          >
            {state === "collapsed" && appearance.background_type !== "image" && (
              <motion.div
                className="flex items-center gap-2"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                transition={{ duration: 0.1 }}
                data-tauri-drag-region
              >
                <div className="w-4 h-4 rounded-full bg-green-500 animate-pulse" />
                <span className="text-white/80 text-base font-medium">Aura</span>
              </motion.div>
            )}

            {state === "collapsed" && appearance.background_type === "image" && (
              <motion.div
                className="absolute inset-0"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                transition={{ duration: 0.1 }}
                data-tauri-drag-region
              />
            )}

            {state === "split" && (
              <>
                <motion.button
                  className="absolute w-11 h-11 rounded-full backdrop-blur-xl flex items-center justify-center hover:brightness-125 transition-colors cursor-pointer"
                  variants={leftButtonVariants}
                  initial="collapsed"
                  animate="split"
                  style={getButtonBackgroundStyle()}
                  onClick={handleScreenshotClick}
                  whileHover={{ scale: 1.1 }}
                  whileTap={{ scale: 0.9 }}
                >
                  <svg
                    className="w-5 h-5 text-white/80"
                    viewBox="0 0 1024 1024"
                    fill="currentColor"
                  >
                    <path d="M213.077333 42.666667a42.666667 42.666667 0 0 1 42.325334 37.674666L255.701333 85.333333l-0.042666 85.333334h384.853333A213.162667 213.162667 0 0 1 853.333333 374.741333l0.170667 9.258667v384h85.205333a42.666667 42.666667 0 0 1 4.992 85.034667L938.666667 853.333333h-85.205334v85.333334a42.666667 42.666667 0 0 1-84.906666 4.992L768.298667 938.666667v-85.333334H383.488A213.162667 213.162667 0 0 1 170.666667 649.258667L170.496 640l-0.042667-384H85.290667a42.666667 42.666667 0 0 1-4.992-85.034667L85.333333 170.666667h85.162667V85.333333a42.666667 42.666667 0 0 1 42.624-42.666666z m42.581334 213.333333v384a127.914667 127.914667 0 0 0 120.32 127.786667l7.509333 0.213333h384.810667V384a127.914667 127.914667 0 0 0-120.277334-127.786667L640.512 256h-384.853333z" />
                    <path d="M341.333333 384a42.666667 42.666667 0 1 1 85.333334 0 42.666667 42.666667 0 0 1-85.333334 0z m2.176 263.509333a21.376 21.376 0 0 1 1.792-21.845333l106.794667-148.48a20.053333 20.053333 0 0 1 31.530667-1.536l9.173333 10.538667a20.096 20.096 0 0 0 30.805333-0.64l26.026667-32.298667a20.096 20.096 0 0 1 33.28 2.816l96.981333 171.52a21.376 21.376 0 0 1 0.042667 20.906667 20.266667 20.266667 0 0 1-17.621333 10.496H361.685333a20.309333 20.309333 0 0 1-18.176-11.477334z" />
                  </svg>
                </motion.button>

                <motion.button
                  className="absolute w-11 h-11 rounded-full backdrop-blur-xl flex items-center justify-center hover:brightness-125 transition-colors cursor-pointer"
                  variants={rightButtonVariants}
                  initial="collapsed"
                  animate="split"
                  style={getButtonBackgroundStyle()}
                  onClick={handleTranslateClick}
                  whileHover={{ scale: 1.1 }}
                  whileTap={{ scale: 0.9 }}
                  disabled={isTranslating}
                >
                  {isTranslating ? (
                    <motion.div
                      className="w-5 h-5 border-2 border-white/80 border-t-transparent rounded-full"
                      animate={{ rotate: 360 }}
                      transition={{ repeat: Infinity, duration: 1, ease: "linear" }}
                    />
                  ) : (
                    <svg
                      className="w-5 h-5 text-white/80"
                      fill="none"
                      stroke="currentColor"
                      viewBox="0 0 24 24"
                    >
                      <path
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        strokeWidth={2}
                        d="M3 5h12M9 3v2m1.048 9.5A18.022 18.022 0 016.412 9m6.088 9h7M11 21l5-10 5 10M12.751 5C11.783 10.77 8.07 15.61 3 18.129"
                      />
                    </svg>
                  )}
                </motion.button>
              </>
            )}
          </motion.div>
        </AnimatePresence>
      </div>
    </div>
  );
}
