import type { AstList, AstView, FieldId, NodeDescriptor, NodeKindId, NodeView } from "@swc-next/ast2";

export interface LiteralDescriptor {
  type: "Literal";
  value: string | number | boolean | null;
  start?: number;
  end?: number;
  raw?: string;
}

export interface EstreeNodeView extends Omit<NodeView, "type"> {
  readonly type: string;
  readonly typeId: NodeKindId;
  readonly start: number;
  readonly end: number;
  readonly params?: EstreeNodeView[];
  get body(): EstreeNodeView | EstreeNodeView[] | null | undefined;
  set body(value: EditNode | readonly EditNode[]);
  get arguments(): EstreeNodeView[] | undefined;
  set arguments(value: readonly EditNode[]);
  get declarations(): EstreeNodeView[] | undefined;
  set declarations(value: readonly EditNode[]);
  get elements(): (EstreeNodeView | null)[] | undefined;
  set elements(value: readonly (EditNode | null)[]);
  get properties(): EstreeNodeView[] | undefined;
  set properties(value: readonly EditNode[]);
  [field: string]: unknown;
}

export interface EstreeContext<State> {
  readonly node: EstreeNodeView;
  readonly nodeId: number;
  readonly parent: EstreeNodeView | null;
  readonly parentId: number;
  /** Physical parent used by native structural edits. */
  readonly nativeParentId: number;
  readonly parentKind: NodeKindId | null;
  readonly kind: NodeKindId;
  /** Native field ID, or zero for the root. */
  readonly fieldId: FieldId | 0;
  readonly type: string;
  readonly key: string | null;
  readonly index: number | null;
  readonly ast: AstView;
  readonly state: State;
  /** Compare a non-computed, non-optional member's name before creating a view. */
  memberPropertyNameEquals(expected: string): boolean;
  skip(): void;
  stop(): void;
  remove(): void;
  ancestors(): EstreeNodeView[];
  ancestorIds(): number[];
  replace(node: EditNode): void;
  insertBefore(nodes: EditNode | readonly EditNode[] | AstList): void;
  insertAfter(nodes: EditNode | readonly EditNode[] | AstList): void;
}

type EditNode = NodeView | EstreeNodeView | NodeDescriptor | LiteralDescriptor;

type Callback<State> = (context: EstreeContext<State>) => void;
type Hook<State> = Callback<State> | { enter?: Callback<State>; leave?: Callback<State> };

export declare function estreeNode(node: NodeView | EstreeNodeView): EstreeNodeView;

export declare function createEstreeWalker<State = unknown>(
  hooks: Record<string | number, Hook<State> | undefined>,
): { walk<Root extends NodeView | EstreeNodeView>(root: Root, state?: State): Root };
