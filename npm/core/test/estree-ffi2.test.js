import assert from "node:assert/strict";
import test from "node:test";
import { createEstreeWalker, estreeNode } from "@swc-next/walker2/estree";
import { Field, generateSync, NodeKind, parseSync } from "../dist/ffi2.js";

test("ESTree names and fields share native nodes and edits", () => {
  const ast = parseSync('import name from "./name"; export const x = {name, y: 2 + 3};');
  const state = [];
  const walker = createEstreeWalker({
    ImportDeclaration(ctx) {
      assert.equal(ctx.node.source.type, "Literal");
      ctx.node.source = { type: "Literal", value: "./name.js", raw: "'./name.js'", start: 17, end: 25 };
      assert.equal(ctx.node.source.raw, "'./name.js'");
      assert.equal(ctx.node.source.start, 17);
      assert.equal(ctx.node.source.end, 25);
    },
    Property(ctx) {
      assert.equal(ctx.parent.type, "ObjectExpression");
      assert.equal(ctx.node.kind, "init");
      assert.equal(ctx.node.key.type, "Identifier");
      ctx.state.push(ctx.node.key.name);
      ctx.node.shorthand = false;
    },
    BinaryExpression: {
      leave(ctx) {
        assert.equal(ctx.node.operator, "+");
        assert.equal(ctx.node.left.type, "Literal");
        ctx.node.right = { type: "Literal", value: 3, raw: "0x3" };
        assert.equal(ctx.node.right.raw, "0x3");
        ctx.replace({ type: "Literal", value: ctx.node.left.value + ctx.node.right.value });
      },
    },
  });
  const program = ast.program;
  assert.equal(walker.walk(program, state), program);
  assert.deepEqual(state, ["name", "y"]);
  assert.match(generateSync(ast.program).code, /name\.js/);
  assert.match(generateSync(ast.program).code, /name: name, y: 5/);
});

test("ESTree child views project JSX names without replacing the native view", () => {
  const ast = parseSync('<x data-testid="x" />;', { lang: "jsx" });
  const attribute = ast.program.body.get(0).expression.openingElement.attributes.get(0);
  const view = estreeNode(attribute);
  assert.equal(view.type, "JSXAttribute");
  assert.equal(view.name.type, "JSXIdentifier");
  assert.equal(view.name.name, "data-testid");
  assert.equal(attribute.type, "JsxAttribute");
  assert.ok(view.isSame(attribute));
});

test("member name checks use the native edge before accessing a view", () => {
  const ast = parseSync('env.target; env["target"]; env?.target;');
  const matches = [];
  createEstreeWalker({
    MemberExpression(ctx) { matches.push(ctx.memberPropertyNameEquals("target")); },
  }).walk(ast.program);
  assert.deepEqual(matches, [true, false, false]);
});

test("functions expose ESTree parameter edges and block bodies", () => {
  const ast = parseSync('function f(a, b = 1, ...rest) { "use strict"; return [a, b]; }');
  const seen = [];
  createEstreeWalker({
    FunctionDeclaration(ctx) {
      assert.equal(ctx.kind, NodeKind.Function);
      assert.deepEqual(ctx.node.params.map(param => param.type), ["Identifier", "AssignmentPattern", "RestElement"]);
      assert.equal(ctx.node.body.type, "BlockStatement");
      assert.equal(ctx.node.body.body[0].directive, "use strict");
    },
    enter(ctx) {
      if (ctx.key === "params") {
        assert.equal(ctx.parentKind, NodeKind.Function);
        assert.notEqual(ctx.nativeParentId, ctx.parentId);
        seen.push([ctx.type, ctx.index]);
      }
      if (ctx.type === "ReturnStatement") assert.equal(ctx.index, 1);
    },
    AssignmentPattern(ctx) {
      assert.equal(ctx.node.left.name, "b");
      ctx.node.right = { type: "Literal", value: 2 };
    },
  }).walk(ast.program);
  assert.deepEqual(seen, [["Identifier", 0], ["AssignmentPattern", 1], ["RestElement", 2]]);
  assert.match(generateSync(ast.program).code, /b = 2/);
});

test("numeric hooks can edit nodes without dispatching on type strings", () => {
  const ast = parseSync("f(1);");
  createEstreeWalker({
    [NodeKind.CallExpression](ctx) {
      assert.equal(ctx.fieldId, Field.expression);
      assert.equal(ctx.node.callee.name, "f");
      assert.equal(ctx.node.arguments[0].value, 1);
      ctx.node.arguments = [ctx.node.arguments[0], { kind: NodeKind.NumericLiteral, value: 2 }];
    },
    [NodeKind.ExpressionStatement](ctx) {
      ctx.insertBefore({ kind: NodeKind.EmptyStatement });
    },
  }).walk(ast.program);
  assert.equal(ast.program.body.length, 2);
  assert.match(generateSync(ast.program).code, /f\(1, 2\)/);
});
