import { Field, NodeKind, NodeView } from "@swc-next/ast2";
import { FieldType, NONE, inlineNodeField, layouts, nativeField } from "@swc-next/ast2/internal";
import { createWalkerWithContext, WalkContext } from "./index.js";
import { estreeAliases, estreeOperators } from "./estree-aliases.js";

const aliases = [];
const nativeNames = new Map();
for (const [native, estree] of Object.entries(estreeAliases)) {
  aliases[NodeKind[native]] = estree;
  const names = nativeNames.get(estree);
  if (names) names.push(native);
  else nativeNames.set(estree, [native]);
}

function alias(kind) {
  return aliases[kind] ?? layouts[kind].name;
}

const dynamicKinds = new Map([
  ["FunctionDeclaration", "Function"], ["FunctionExpression", "Function"],
  ["ClassDeclaration", "Class"], ["ClassExpression", "Class"],
]);
const structuralHooks = new Map([
  ["FormalParameter", ["AssignmentPattern"]],
  ["Function", ["FunctionDeclaration", "FunctionExpression"]],
  ["Class", ["ClassDeclaration", "ClassExpression"]],
]);
nativeNames.set("BlockStatement", ["BlockStatement", "FunctionBody"]);
aliases[NodeKind.FunctionBody] = "BlockStatement";
nativeNames.set("ExpressionStatement", ["ExpressionStatement", "Directive"]);
aliases[NodeKind.Directive] = "ExpressionStatement";

function projectedType(ast, id, kind) {
  switch (kind) {
    case NodeKind.Function: return ast.getField(id, Field.functionType, kind);
    case NodeKind.Class: return ast.getField(id, Field.classType, kind);
    case NodeKind.FormalParameter:
      if (ast.ref(id, Field.initializer) !== NONE) return "AssignmentPattern";
      break;
  }
  return alias(kind);
}

function hidden(ast, id, kind) {
  return kind === NodeKind.FormalParameters ||
    kind === NodeKind.FormalParameter && ast.ref(id, Field.initializer) === NONE;
}

function viewAt(ast, id) {
  return id === NONE ? null : new EstreeNodeView(ast, id, ast._kindAt(id));
}

function list(node, field) {
  return node.ast.list(node.nodeId, field);
}

// A requested array is a snapshot. Keep traversal and edits on the underlying slots.
function array(node, field) {
  if (nativeField(node.typeId, field)?.[2] !== FieldType.List) return undefined;
  const items = list(node, field);
  const values = new Array(items.length);
  for (let index = 0; index < values.length; index++) {
    values[index] = viewAt(node.ast, items.nodeId(index));
  }
  return values;
}

function params(node) {
  const ast = node.ast;
  const container = ast.ref(node.nodeId, Field.params);
  const items = ast.list(container, Field.items);
  const values = [];
  const receiver = ast.ref(node.nodeId, Field.thisParam);
  if (receiver !== NONE) values.push(viewAt(ast, receiver));
  for (let index = 0; index < items.length; index++) {
    let id = items.nodeId(index);
    const kind = ast._kindAt(id);
    if (kind === NodeKind.FormalParameter && hidden(ast, id, kind)) {
      id = ast.ref(id, Field.pattern);
    }
    values.push(viewAt(ast, id));
  }
  const rest = ast.ref(container, Field.rest);
  if (rest !== NONE) values.push(viewAt(ast, rest));
  return values;
}

function child(node, field) {
  const ast = node.ast;
  const id = node.nodeId;
  const inline = inlineNodeField(node.typeId, field);
  let childId;
  if (inline < 0) {
    childId = ast.ref(id, field);
  } else {
    const row = ast.row(id);
    const view = row === -1 ? ast._view : ast._arena.view;
    childId = ast.childAt(id, ast._payloadAt(id, row) + (inline & 15), (inline & 16) !== 0, view);
  }
  return viewAt(ast, childId);
}

function nativeReplacement(node) {
  if (node instanceof NodeView || node?.type !== "Literal") return node;
  const { start, end, value, raw } = node;
  const spelling = raw === undefined ? {} : { raw };
  if (typeof value === "string") return { kind: NodeKind.StringLiteral, start, end, value, ...spelling };
  if (typeof value === "number") return { kind: NodeKind.NumericLiteral, start, end, value, ...spelling };
  if (typeof value === "boolean") return { kind: NodeKind.BooleanLiteral, start, end, value };
  if (value === null && node.regex === undefined) return { kind: NodeKind.NullLiteral, start, end };
  throw new TypeError("Unsupported ESTree literal replacement");
}

// Scalar field setters already know which native slot owns the replacement.
function literalForField(ast, node) {
  if (node instanceof NodeView || node?.type !== "Literal") return node;
  const { start, end, value, raw } = node;
  let kind;
  switch (typeof value) {
    case "string": kind = NodeKind.StringLiteral; break;
    case "number": kind = NodeKind.NumericLiteral; break;
    default: return nativeReplacement(node);
  }
  const byteStart = start === undefined ? 0 : ast.utf8Offset(start);
  const byteEnd = end === undefined ? byteStart : ast.utf8Offset(end);
  const literal = ast.new_node(kind, byteStart, byteEnd);
  literal.value = value;
  if (raw !== undefined) literal.raw = raw;
  return literal;
}

class EstreeNodeView extends NodeView {
  get type() { return projectedType(this.ast, this.nodeId, this.typeId); }
  get body() {
    const descriptor = nativeField(this.typeId, Field.body);
    if (descriptor?.[2] === FieldType.List) {
      const statements = array(this, Field.body);
      const directives = array(this, Field.directives);
      return directives?.length ? directives.concat(statements) : statements;
    }
    if (descriptor?.[2] === FieldType.Node) return child(this, Field.body);
    return super.body;
  }
  set body(value) {
    const kind = this.typeId;
    if (nativeField(kind, Field.directives)?.[2] === FieldType.List &&
        list(this, Field.directives).length !== 0) {
      throw new TypeError("Edit a body with directives through the walker context");
    }
    super.body = nativeInsertions(value);
  }
  get params() {
    return nativeField(this.typeId, Field.params)?.[2] === FieldType.Node
      ? params(this) : array(this, Field.params);
  }
  get declarations() { return array(this, Field.declarators); }
  set declarations(value) { super.declarators = nativeInsertions(value); }
  get arguments() { return array(this, Field.arguments); }
  set arguments(value) { super.arguments = nativeInsertions(value); }
  get elements() { return array(this, Field.elements); }
  set elements(value) { super.elements = nativeInsertions(value); }
  get properties() { return array(this, Field.properties); }
  set properties(value) { super.properties = nativeInsertions(value); }
  get expression() {
    return nativeField(this.typeId, Field.expression)?.[2] === FieldType.Node
      ? child(this, Field.expression) : super.expression;
  }
  set expression(value) { super.expression = literalForField(this.ast, value); }
  get directive() {
    return this.typeId === NodeKind.Directive ? super.value : null;
  }
  get argument() { return child(this, Field.argument); }
  set argument(value) { super.argument = literalForField(this.ast, value); }
  get callee() { return child(this, Field.callee); }
  set callee(value) { super.callee = literalForField(this.ast, value); }
  get object() { return child(this, Field.object); }
  set object(value) { super.object = literalForField(this.ast, value); }
  get property() { return child(this, Field.property); }
  set property(value) { super.property = literalForField(this.ast, value); }
  get left() { return child(this, this.typeId === NodeKind.FormalParameter ? Field.pattern : Field.left); }
  set left(value) {
    if (this.typeId === NodeKind.FormalParameter) super.pattern = value;
    else super.left = literalForField(this.ast, value);
  }
  get right() { return child(this, this.typeId === NodeKind.FormalParameter ? Field.initializer : Field.right); }
  set right(value) {
    value = literalForField(this.ast, value);
    if (this.typeId === NodeKind.FormalParameter) super.initializer = value;
    else super.right = value;
  }
  get key() { return child(this, Field.key); }
  set key(value) { super.key = literalForField(this.ast, value); }
  get source() { return child(this, Field.source); }
  set source(value) { super.source = literalForField(this.ast, value); }
  get name() {
    return this.typeId === NodeKind.JsxAttribute ? child(this, Field.name) : super.name;
  }
  set name(value) { super.name = value; }
  get kind() {
    const kind = super.kind;
    return this.typeId === NodeKind.ObjectProperty ? kind.toLowerCase() : kind;
  }
  get operator() {
    const operator = super.operator;
    return estreeOperators[operator] ?? operator;
  }
  get value() {
    switch (this.typeId) {
      case NodeKind.NullLiteral: return null;
      case NodeKind.NumericLiteral: return this._numberValue();
      case NodeKind.BigIntLiteral: return BigInt(super.raw.replaceAll("_", ""));
      case NodeKind.RegExpLiteral:
        try { return new RegExp(this.pattern, this.flags); } catch { return null; }
      case NodeKind.JsxAttribute:
      case NodeKind.ObjectProperty: return child(this, Field.value);
      default: return super.value;
    }
  }
  set value(value) {
    if (this.typeId === NodeKind.NumericLiteral) this._setNumberValue(value);
    else super.value = literalForField(this.ast, value);
  }
  get raw() {
    switch (this.typeId) {
      case NodeKind.NullLiteral: return "null";
      case NodeKind.BooleanLiteral: return this.value ? "true" : "false";
      case NodeKind.BigIntLiteral:
      case NodeKind.RegExpLiteral: return this.ast.text(this.nodeId);
      default: return super.raw;
    }
  }
  set raw(value) { super.raw = value; }
}

/** Create an opt-in ESTree field view over an existing native node. */
export function estreeNode(node) {
  if (!(node instanceof NodeView)) throw new TypeError("Expected a native NodeView");
  return new EstreeNodeView(node.ast, node.nodeId, node.typeId);
}

function nativeInsertions(nodes) {
  return Array.isArray(nodes) ? nodes.map(nativeReplacement) : nativeReplacement(nodes);
}

class EstreeContext extends WalkContext {
  get node() { return this._projectNode(EstreeNodeView); }
  get type() { return projectedType(this.ast, this.nodeId, this.kind); }
  get nativeParentId() { return super.parentId; }
  get parentId() {
    const id = super.parentId;
    const ast = this.ast;
    if (id === NONE || !hidden(ast, id, ast._kindAt(id))) return id;
    const ancestors = super.ancestorIds();
    for (let i = ancestors.length - 2; i >= 0; i--) {
      const parent = ancestors[i];
      if (!hidden(ast, parent, ast._kindAt(parent))) return parent;
    }
    return NONE;
  }
  get parentKind() {
    const id = this.parentId;
    return id === NONE ? null : this.ast._kindAt(id);
  }
  get parent() { return viewAt(this.ast, this.parentId); }
  ancestors() { return this.ancestorIds().map(id => viewAt(this.ast, id)); }
  ancestorIds() {
    const ast = this.ast;
    return super.ancestorIds().filter(id => !hidden(ast, id, ast._kindAt(id)));
  }
  get key() {
    const field = this.fieldId;
    if (field === Field.declarators) return "declarations";
    if (field === Field.directives) return "body";
    if (field === Field.thisParam) return "params";
    if (field === Field.items || field === Field.rest || field === Field.pattern || field === Field.initializer) {
      const ast = this.ast;
      const parent = super.parentId;
      if (parent !== NONE) {
        const kind = ast._kindAt(parent);
        if (kind === NodeKind.FormalParameters) return "params";
        if (kind === NodeKind.FormalParameter) {
          if (field === Field.initializer) return "right";
          if (field === Field.pattern) return hidden(ast, parent, kind) ? "params" : "left";
        }
      }
    }
    return super.key;
  }
  get index() {
    const field = this.fieldId;
    if (field === Field.body) {
      const index = super.index;
      if (index === null) return null;
      const ast = this.ast;
      const parent = super.parentId;
      const kind = ast._kindAt(parent);
      if (nativeField(kind, Field.directives)?.[2] === FieldType.List) {
        return ast.list(parent, Field.directives).length + index;
      }
      return index;
    }
    if (this.key !== "params") return super.index;
    const ast = this.ast;
    const parent = this.parentId;
    if (parent === NONE) return super.index;
    const container = ast.ref(parent, Field.params);
    if (container === NONE) return super.index;
    const offset = ast.ref(parent, Field.thisParam) === NONE ? 0 : 1;
    if (field === Field.thisParam) return 0;
    if (field === Field.items) {
      const index = super.index;
      return index === null ? null : index + offset;
    }
    const items = ast.list(container, Field.items);
    if (field === Field.rest) return items.length + offset;
    const nativeParent = super.parentId;
    for (let index = 0; index < items.length; index++) {
      if (items.nodeId(index) === nativeParent) return index + offset;
    }
    return null;
  }
  insertBefore(nodes) { super.insertBefore(nativeInsertions(nodes)); }
  insertAfter(nodes) { super.insertAfter(nativeInsertions(nodes)); }
  replace(value) { super.replace(nativeReplacement(value)); }
  memberPropertyNameEquals(expected) {
    return this.ast.memberPropertyNameEquals(this.nodeId, expected);
  }
}

/** Traverse native edges, calling hooks by their ESTree aliases. */
export function createEstreeWalker(hooks) {
  if (hooks === null || typeof hooks !== "object") throw new TypeError("Expected an ESTree hooks object");
  const nativeHooks = Object.create(null);
  const selected = new Map();
  for (const [name, hook] of Object.entries(hooks)) {
    if (hook === undefined) continue;
    if (name === "enter" || name === "leave") {
      if (typeof hook !== "function") throw new TypeError(`Invalid ESTree hook: ${name}`);
      nativeHooks[name] = ctx => {
        if (!hidden(ctx.ast, ctx.nodeId, ctx.kind)) return hook(ctx);
      };
      continue;
    }
    const kind = /^(0|[1-9]\d*)$/.test(name) ? layouts[Number(name)] : undefined;
    const native = kind?.name ?? dynamicKinds.get(name);
    if (dynamicKinds.has(name) || name === "AssignmentPattern") selected.set(name, hook);
    if (dynamicKinds.has(name)) continue;
    for (const target of native ? [native] : nativeNames.get(name) ?? [name]) {
      if (nativeHooks[target] !== undefined) throw new TypeError(`Duplicate ESTree hook: ${name}`);
      nativeHooks[target] = hook;
    }
  }
  for (const [native, names] of structuralHooks) {
    const entries = names.filter(name => selected.has(name));
    if (!entries.length) continue;
    if (nativeHooks[native] !== undefined) throw new TypeError(`Duplicate ESTree hook: ${native}`);
    const handlers = new Map(entries.map(name => {
      const hook = selected.get(name);
      if (typeof hook === "function") return [name, { enter: hook }];
      if (!hook || typeof hook !== "object" ||
          Object.entries(hook).some(([key, value]) =>
            (key !== "enter" && key !== "leave") || value !== undefined && typeof value !== "function")) {
        throw new TypeError(`Invalid ESTree hook: ${name}`);
      }
      return [name, hook];
    }));
    const dispatch = phase => ctx => {
      const handler = handlers.get(ctx.type)?.[phase];
      if (handler) return handler(ctx);
    };
    nativeHooks[native] = {
      enter: entries.some(name => handlers.get(name).enter) ? dispatch("enter") : undefined,
      leave: entries.some(name => handlers.get(name).leave) ? dispatch("leave") : undefined,
    };
  }
  return createWalkerWithContext(nativeHooks, EstreeContext);
}
