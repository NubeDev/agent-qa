// eslint.config.js: project rules for a React + TypeScript screen (docs/LINTS.md).
// Needs: eslint, typescript-eslint. Run: eslint .
// Every message says what to use instead. Rename the helper paths at the bottom to your own.
import tseslint from "typescript-eslint";

/** Rules written as selectors over the syntax tree: no plugin to maintain. */
const restricted = [
  // Times in the browser's zone instead of the site's.
  {
    selector: "CallExpression[callee.property.name=/^toLocale(Date|Time)?String$/]",
    message: "Format times and numbers with the helpers in src/format.ts: this uses the browser's zone and locale, not the site's.",
  },
  {
    selector: "NewExpression[callee.object.name='Intl'][callee.property.name=/^(DateTimeFormat|NumberFormat)$/]",
    message: "Format times and numbers with the helpers in src/format.ts.",
  },
  // Raw float noise in a view.
  {
    selector: "CallExpression[callee.property.name='toFixed']",
    message: "Format a value with formatValue() in src/format.ts, which knows the point's unit and precision.",
  },
  // The screen and the server must agree: no operation called by name.
  {
    selector: "CallExpression[callee.name='call'][arguments.0.type='Literal']",
    message: "Call the node through the generated client (src/api/generated.ts), not call(\"name\"): a renamed operation must be a type error.",
  },
  // One place decides who may do what.
  {
    selector: "MemberExpression[property.name=/^(role|roles|isAdmin)$/]",
    message: "Ask useCan() what this user may do here. A role name read in a view goes out of step with the server's rule.",
  },
  // Controls that do something.
  {
    selector:
      "JSXOpeningElement[name.name='button']:not(:has(JSXAttribute[name.name='onClick'])):not(:has(JSXAttribute[name.name='type'][value.value='submit'])):not(:has(JSXSpreadAttribute))",
    message: "A <button> needs an onClick, or type=\"submit\" inside a form.",
  },
  {
    selector: "JSXAttribute[name.name=/^on[A-Z]/] > JSXExpressionContainer > ArrowFunctionExpression > BlockStatement[body.length=0]",
    message: "An empty handler is a dead control. Wire it or remove the control.",
  },
];

const tests = ["**/*.test.ts", "**/*.test.tsx", "**/*.spec.ts"];

export default tseslint.config(
  { ignores: ["dist/**", "node_modules/**", "src/api/generated.ts"] },
  {
    files: ["src/**/*.ts", "src/**/*.tsx"],
    languageOptions: {
      parser: tseslint.parser,
      parserOptions: { ecmaFeatures: { jsx: true } },
    },
    rules: {
      "no-restricted-syntax": ["error", ...restricted],
      // Requests that skip the session, the error handling and the retry.
      "no-restricted-globals": [
        "error",
        { name: "fetch", message: "Use the generated client (src/api/generated.ts)." },
        { name: "XMLHttpRequest", message: "Use the generated client (src/api/generated.ts)." },
      ],
      "no-console": ["error", { allow: ["warn", "error"] }],
    },
  },
  // The one helper for each concern is where the banned call is allowed.
  {
    files: ["src/format.ts", "src/api/client.ts", "src/api/useCan.ts"],
    rules: { "no-restricted-syntax": "off", "no-restricted-globals": "off" },
  },
  // Tests: nothing focused, nothing skipped without a reason.
  {
    files: tests,
    languageOptions: { parser: tseslint.parser },
    rules: {
      "no-restricted-syntax": [
        "error",
        { selector: "CallExpression[callee.property.name='only']", message: "A focused test (.only) stops every other test in the file from running." },
        { selector: "CallExpression[callee.property.name='skip'][arguments.length<2]", message: "A skipped test needs a reason: test.skip(condition, \"#issue: why\")." },
      ],
    },
  },
);
