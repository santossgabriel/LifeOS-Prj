/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        ink: "#0f1115",
        panel: "#171a21",
        panel2: "#20242d",
        line: "#2e3440",
        text: "#eef2f7",
        muted: "#9aa4b2",
        brand: "#8fb3ff",
        ok: "#7dd3a7",
        warn: "#f2c66d",
        danger: "#f87171"
      }
    }
  },
  plugins: []
};
