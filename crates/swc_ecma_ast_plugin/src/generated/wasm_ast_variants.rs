#![allow(clippy::too_many_arguments)]
use crate::*;
impl Ast<'_> {
    #[inline]
    pub fn stmt_block_statement(&mut self, span: Span, body: SubRange<Stmt>) -> Stmt {
        Stmt::BlockStatement(self.block_statement(span, body).into())
    }
    #[inline]
    pub fn stmt_break_statement(&mut self, span: Span, label: Option<LabelIdentifier>) -> Stmt {
        Stmt::BreakStatement(self.break_statement(span, label).into())
    }
    #[inline]
    pub fn stmt_continue_statement(&mut self, span: Span, label: Option<LabelIdentifier>) -> Stmt {
        Stmt::ContinueStatement(self.continue_statement(span, label).into())
    }
    #[inline]
    pub fn stmt_debugger_statement(&mut self, span: Span) -> Stmt {
        Stmt::DebuggerStatement(self.debugger_statement(span).into())
    }
    #[inline]
    pub fn stmt_do_while_statement(&mut self, span: Span, body: Stmt, test: Expr) -> Stmt {
        Stmt::DoWhileStatement(self.do_while_statement(span, body, test).into())
    }
    #[inline]
    pub fn stmt_empty_statement(&mut self, span: Span) -> Stmt {
        Stmt::EmptyStatement(self.empty_statement(span).into())
    }
    #[inline]
    pub fn stmt_expression_statement(&mut self, span: Span, expression: Expr) -> Stmt {
        Stmt::ExpressionStatement(self.expression_statement(span, expression).into())
    }
    #[inline]
    pub fn stmt_for_in_statement(
        &mut self,
        span: Span,
        left: ForStatementLeft,
        right: Expr,
        body: Stmt,
    ) -> Stmt {
        Stmt::ForInStatement(self.for_in_statement(span, left, right, body).into())
    }
    #[inline]
    pub fn stmt_for_of_statement(
        &mut self,
        span: Span,
        left: ForStatementLeft,
        right: Expr,
        body: Stmt,
        r#await: bool,
    ) -> Stmt {
        Stmt::ForOfStatement(
            self.for_of_statement(span, left, right, body, r#await)
                .into(),
        )
    }
    #[inline]
    pub fn stmt_for_statement(
        &mut self,
        span: Span,
        init: Option<ForStatementInit>,
        test: Option<Expr>,
        update: Option<Expr>,
        body: Stmt,
    ) -> Stmt {
        Stmt::ForStatement(self.for_statement(span, init, test, update, body).into())
    }
    #[inline]
    pub fn stmt_if_statement(
        &mut self,
        span: Span,
        test: Expr,
        consequent: Stmt,
        alternate: Option<Stmt>,
    ) -> Stmt {
        Stmt::IfStatement(self.if_statement(span, test, consequent, alternate).into())
    }
    #[inline]
    pub fn stmt_labeled_statement(
        &mut self,
        span: Span,
        label: LabelIdentifier,
        body: Stmt,
    ) -> Stmt {
        Stmt::LabeledStatement(self.labeled_statement(span, label, body).into())
    }
    #[inline]
    pub fn stmt_return_statement(&mut self, span: Span, argument: Option<Expr>) -> Stmt {
        Stmt::ReturnStatement(self.return_statement(span, argument).into())
    }
    #[inline]
    pub fn stmt_switch_statement(
        &mut self,
        span: Span,
        discriminant: Expr,
        cases: SubRange<SwitchCase>,
    ) -> Stmt {
        Stmt::SwitchStatement(self.switch_statement(span, discriminant, cases).into())
    }
    #[inline]
    pub fn stmt_throw_statement(&mut self, span: Span, argument: Expr) -> Stmt {
        Stmt::ThrowStatement(self.throw_statement(span, argument).into())
    }
    #[inline]
    pub fn stmt_try_statement(
        &mut self,
        span: Span,
        block: BlockStatement,
        handler: Option<CatchClause>,
        finalizer: Option<BlockStatement>,
    ) -> Stmt {
        Stmt::TryStatement(self.try_statement(span, block, handler, finalizer).into())
    }
    #[inline]
    pub fn stmt_while_statement(&mut self, span: Span, test: Expr, body: Stmt) -> Stmt {
        Stmt::WhileStatement(self.while_statement(span, test, body).into())
    }
    #[inline]
    pub fn stmt_with_statement(&mut self, span: Span, object: Expr, body: Stmt) -> Stmt {
        Stmt::WithStatement(self.with_statement(span, object, body).into())
    }
    #[inline]
    pub fn stmt_decl_variable_declaration(
        &mut self,
        span: Span,
        kind: VariableKind,
        declarators: SubRange<VariableDeclarator>,
        declare: bool,
    ) -> Stmt {
        Stmt::Declaration(Decl::VariableDeclaration(
            self.variable_declaration(span, kind, declarators, declare)
                .into(),
        ))
    }
    #[inline]
    pub fn stmt_decl_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> Stmt {
        Stmt::Declaration(Decl::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn stmt_decl_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> Stmt {
        Stmt::Declaration(Decl::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn stmt_decl_ts_function(
        &mut self,
        span: Span,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        generator: bool,
        r#async: bool,
        declare: bool,
    ) -> Stmt {
        Stmt::Declaration(Decl::TsFunction(
            self.ts_function(
                span,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                generator,
                r#async,
                declare,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn stmt_decl_ts_type_alias_declaration(
        &mut self,
        span: Span,
        id: BindingIdentifier,
        type_parameters: Option<TsTypeParameterDeclaration>,
        type_annotation: TsType,
        declare: bool,
    ) -> Stmt {
        Stmt::Declaration(Decl::TsTypeAliasDeclaration(
            self.ts_type_alias_declaration(span, id, type_parameters, type_annotation, declare)
                .into(),
        ))
    }
    #[inline]
    pub fn stmt_decl_ts_interface_declaration(
        &mut self,
        span: Span,
        id: BindingIdentifier,
        type_parameters: Option<TsTypeParameterDeclaration>,
        extends: SubRange<TsInterfaceHeritage>,
        body: TsInterfaceBody,
        declare: bool,
    ) -> Stmt {
        Stmt::Declaration(Decl::TsInterfaceDeclaration(
            self.ts_interface_declaration(span, id, type_parameters, extends, body, declare)
                .into(),
        ))
    }
    #[inline]
    pub fn stmt_decl_ts_enum_declaration(
        &mut self,
        span: Span,
        id: BindingIdentifier,
        body: TsEnumBody,
        is_const: bool,
        declare: bool,
    ) -> Stmt {
        Stmt::Declaration(Decl::TsEnumDeclaration(
            self.ts_enum_declaration(span, id, body, is_const, declare)
                .into(),
        ))
    }
    #[inline]
    pub fn stmt_decl_ts_module_declaration(
        &mut self,
        span: Span,
        id: TsModuleName,
        attributes: Option<TsTypeLiteral>,
        body: Option<TsModuleBody>,
        kind: TsModuleDeclarationKind,
        declare: bool,
    ) -> Stmt {
        Stmt::Declaration(Decl::TsModuleDeclaration(
            self.ts_module_declaration(span, id, attributes, body, kind, declare)
                .into(),
        ))
    }
    #[inline]
    pub fn stmt_decl_ts_global_declaration(
        &mut self,
        span: Span,
        id: IdentifierName,
        body: TsModuleBlock,
        declare: bool,
    ) -> Stmt {
        Stmt::Declaration(Decl::TsGlobalDeclaration(
            self.ts_global_declaration(span, id, body, declare).into(),
        ))
    }
    #[inline]
    pub fn stmt_decl_ts_import_equals_declaration(
        &mut self,
        span: Span,
        id: BindingIdentifier,
        module_reference: TsModuleReference,
        import_kind: ImportOrExportKind,
    ) -> Stmt {
        Stmt::Declaration(Decl::TsImportEqualsDeclaration(
            self.ts_import_equals_declaration(span, id, module_reference, import_kind)
                .into(),
        ))
    }
    #[inline]
    pub fn stmt_import_declaration(
        &mut self,
        span: Span,
        specifiers: SubRange<ImportDeclarationSpecifier>,
        source: StringLiteral,
        attributes: SubRange<ImportAttribute>,
        phase: Option<ImportPhase>,
        import_kind: ImportOrExportKind,
    ) -> Stmt {
        Stmt::ImportDeclaration(
            self.import_declaration(span, specifiers, source, attributes, phase, import_kind)
                .into(),
        )
    }
    #[inline]
    pub fn stmt_export_named_declaration(
        &mut self,
        span: Span,
        declaration: Option<Decl>,
        specifiers: SubRange<ExportSpecifier>,
        source: Option<StringLiteral>,
        attributes: SubRange<ImportAttribute>,
        export_kind: ImportOrExportKind,
    ) -> Stmt {
        Stmt::ExportNamedDeclaration(
            self.export_named_declaration(
                span,
                declaration,
                specifiers,
                source,
                attributes,
                export_kind,
            )
            .into(),
        )
    }
    #[inline]
    pub fn stmt_export_default_declaration(
        &mut self,
        span: Span,
        declaration: ExportDefaultDeclarationKind,
    ) -> Stmt {
        Stmt::ExportDefaultDeclaration(self.export_default_declaration(span, declaration).into())
    }
    #[inline]
    pub fn stmt_export_all_declaration(
        &mut self,
        span: Span,
        exported: Option<ModuleExportName>,
        source: StringLiteral,
        attributes: SubRange<ImportAttribute>,
        export_kind: ImportOrExportKind,
    ) -> Stmt {
        Stmt::ExportAllDeclaration(
            self.export_all_declaration(span, exported, source, attributes, export_kind)
                .into(),
        )
    }
    #[inline]
    pub fn stmt_ts_export_assignment(&mut self, span: Span, expression: Expr) -> Stmt {
        Stmt::TsExportAssignment(self.ts_export_assignment(span, expression).into())
    }
    #[inline]
    pub fn stmt_ts_namespace_export_declaration(&mut self, span: Span, id: IdentifierName) -> Stmt {
        Stmt::TsNamespaceExportDeclaration(self.ts_namespace_export_declaration(span, id).into())
    }
    #[inline]
    pub fn decl_variable_declaration(
        &mut self,
        span: Span,
        kind: VariableKind,
        declarators: SubRange<VariableDeclarator>,
        declare: bool,
    ) -> Decl {
        Decl::VariableDeclaration(
            self.variable_declaration(span, kind, declarators, declare)
                .into(),
        )
    }
    #[inline]
    pub fn decl_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> Decl {
        Decl::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        )
    }
    #[inline]
    pub fn decl_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> Decl {
        Decl::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        )
    }
    #[inline]
    pub fn decl_ts_function(
        &mut self,
        span: Span,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        generator: bool,
        r#async: bool,
        declare: bool,
    ) -> Decl {
        Decl::TsFunction(
            self.ts_function(
                span,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                generator,
                r#async,
                declare,
            )
            .into(),
        )
    }
    #[inline]
    pub fn decl_ts_type_alias_declaration(
        &mut self,
        span: Span,
        id: BindingIdentifier,
        type_parameters: Option<TsTypeParameterDeclaration>,
        type_annotation: TsType,
        declare: bool,
    ) -> Decl {
        Decl::TsTypeAliasDeclaration(
            self.ts_type_alias_declaration(span, id, type_parameters, type_annotation, declare)
                .into(),
        )
    }
    #[inline]
    pub fn decl_ts_interface_declaration(
        &mut self,
        span: Span,
        id: BindingIdentifier,
        type_parameters: Option<TsTypeParameterDeclaration>,
        extends: SubRange<TsInterfaceHeritage>,
        body: TsInterfaceBody,
        declare: bool,
    ) -> Decl {
        Decl::TsInterfaceDeclaration(
            self.ts_interface_declaration(span, id, type_parameters, extends, body, declare)
                .into(),
        )
    }
    #[inline]
    pub fn decl_ts_enum_declaration(
        &mut self,
        span: Span,
        id: BindingIdentifier,
        body: TsEnumBody,
        is_const: bool,
        declare: bool,
    ) -> Decl {
        Decl::TsEnumDeclaration(
            self.ts_enum_declaration(span, id, body, is_const, declare)
                .into(),
        )
    }
    #[inline]
    pub fn decl_ts_module_declaration(
        &mut self,
        span: Span,
        id: TsModuleName,
        attributes: Option<TsTypeLiteral>,
        body: Option<TsModuleBody>,
        kind: TsModuleDeclarationKind,
        declare: bool,
    ) -> Decl {
        Decl::TsModuleDeclaration(
            self.ts_module_declaration(span, id, attributes, body, kind, declare)
                .into(),
        )
    }
    #[inline]
    pub fn decl_ts_global_declaration(
        &mut self,
        span: Span,
        id: IdentifierName,
        body: TsModuleBlock,
        declare: bool,
    ) -> Decl {
        Decl::TsGlobalDeclaration(self.ts_global_declaration(span, id, body, declare).into())
    }
    #[inline]
    pub fn decl_ts_import_equals_declaration(
        &mut self,
        span: Span,
        id: BindingIdentifier,
        module_reference: TsModuleReference,
        import_kind: ImportOrExportKind,
    ) -> Decl {
        Decl::TsImportEqualsDeclaration(
            self.ts_import_equals_declaration(span, id, module_reference, import_kind)
                .into(),
        )
    }
    #[inline]
    pub fn expr_identifier_reference(&mut self, span: Span, name: AstUtf8) -> Expr {
        Expr::IdentifierReference(self.identifier_reference(span, name).into())
    }
    #[inline]
    pub fn expr_this_expression(&mut self, span: Span) -> Expr {
        Expr::ThisExpression(self.this_expression(span).into())
    }
    #[inline]
    pub fn expr_super(&mut self, span: Span) -> Expr {
        Expr::Super(self.super_(span).into())
    }
    #[inline]
    pub fn expr_meta_property(
        &mut self,
        span: Span,
        meta: IdentifierName,
        property: IdentifierName,
    ) -> Expr {
        Expr::MetaProperty(self.meta_property(span, meta, property).into())
    }
    #[inline]
    pub fn expr_string_literal(&mut self, span: Span, value: AstWtf8, raw: AstUtf8) -> Expr {
        Expr::StringLiteral(self.string_literal(span, value, raw).into())
    }
    #[inline]
    pub fn expr_numeric_literal(&mut self, span: Span, value: f64, raw: Option<AstUtf8>) -> Expr {
        Expr::NumericLiteral(self.numeric_literal(span, value, raw).into())
    }
    #[inline]
    pub fn expr_big_int_literal(&mut self, span: Span, raw: AstUtf8) -> Expr {
        Expr::BigIntLiteral(self.big_int_literal(span, raw).into())
    }
    #[inline]
    pub fn expr_boolean_literal(&mut self, span: Span, value: bool) -> Expr {
        Expr::BooleanLiteral(self.boolean_literal(span, value).into())
    }
    #[inline]
    pub fn expr_null_literal(&mut self, span: Span) -> Expr {
        Expr::NullLiteral(self.null_literal(span).into())
    }
    #[inline]
    pub fn expr_reg_exp_literal(&mut self, span: Span, pattern: AstUtf8, flags: AstUtf8) -> Expr {
        Expr::RegExpLiteral(self.reg_exp_literal(span, pattern, flags).into())
    }
    #[inline]
    pub fn expr_template_literal(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        expressions: SubRange<Expr>,
    ) -> Expr {
        Expr::TemplateLiteral(self.template_literal(span, quasis, expressions).into())
    }
    #[inline]
    pub fn expr_binary_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: BinaryOperator,
    ) -> Expr {
        Expr::BinaryExpression(self.binary_expression(span, left, right, operator).into())
    }
    #[inline]
    pub fn expr_logical_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: LogicalOperator,
    ) -> Expr {
        Expr::LogicalExpression(self.logical_expression(span, left, right, operator).into())
    }
    #[inline]
    pub fn expr_unary_expression(
        &mut self,
        span: Span,
        argument: Expr,
        operator: UnaryOperator,
    ) -> Expr {
        Expr::UnaryExpression(self.unary_expression(span, argument, operator).into())
    }
    #[inline]
    pub fn expr_update_expression(
        &mut self,
        span: Span,
        argument: SimpleAssignmentTarget,
        operator: UpdateOperator,
        prefix: bool,
    ) -> Expr {
        Expr::UpdateExpression(
            self.update_expression(span, argument, operator, prefix)
                .into(),
        )
    }
    #[inline]
    pub fn expr_assignment_expression(
        &mut self,
        span: Span,
        left: AssignmentTarget,
        right: Expr,
        operator: AssignmentOperator,
    ) -> Expr {
        Expr::AssignmentExpression(
            self.assignment_expression(span, left, right, operator)
                .into(),
        )
    }
    #[inline]
    pub fn expr_conditional_expression(
        &mut self,
        span: Span,
        test: Expr,
        consequent: Expr,
        alternate: Expr,
    ) -> Expr {
        Expr::ConditionalExpression(
            self.conditional_expression(span, test, consequent, alternate)
                .into(),
        )
    }
    #[inline]
    pub fn expr_sequence_expression(&mut self, span: Span, expressions: SubRange<Expr>) -> Expr {
        Expr::SequenceExpression(self.sequence_expression(span, expressions).into())
    }
    #[inline]
    pub fn expr_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> Expr {
        Expr::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        )
    }
    #[inline]
    pub fn expr_call_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
        optional: bool,
        pure: bool,
    ) -> Expr {
        Expr::CallExpression(
            self.call_expression(span, callee, type_arguments, arguments, optional, pure)
                .into(),
        )
    }
    #[inline]
    pub fn expr_chain_expression(&mut self, span: Span, expression: Expr) -> Expr {
        Expr::ChainExpression(self.chain_expression(span, expression).into())
    }
    #[inline]
    pub fn expr_new_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
    ) -> Expr {
        Expr::NewExpression(
            self.new_expression(span, callee, type_arguments, arguments)
                .into(),
        )
    }
    #[inline]
    pub fn expr_tagged_template_expression(
        &mut self,
        span: Span,
        tag: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        quasi: TemplateLiteral,
    ) -> Expr {
        Expr::TaggedTemplateExpression(
            self.tagged_template_expression(span, tag, type_arguments, quasi)
                .into(),
        )
    }
    #[inline]
    pub fn expr_arrow_function_expression(
        &mut self,
        span: Span,
        expression: bool,
        r#async: bool,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: ArrowFunctionBody,
    ) -> Expr {
        Expr::ArrowFunctionExpression(
            self.arrow_function_expression(
                span,
                expression,
                r#async,
                type_parameters,
                params,
                return_type,
                body,
            )
            .into(),
        )
    }
    #[inline]
    pub fn expr_array_expression(
        &mut self,
        span: Span,
        elements: SubRange<Option<Argument>>,
    ) -> Expr {
        Expr::ArrayExpression(self.array_expression(span, elements).into())
    }
    #[inline]
    pub fn expr_object_expression(
        &mut self,
        span: Span,
        properties: SubRange<ObjectPropertyKind>,
    ) -> Expr {
        Expr::ObjectExpression(self.object_expression(span, properties).into())
    }
    #[inline]
    pub fn expr_parenthesized_expression(&mut self, span: Span, expression: Expr) -> Expr {
        Expr::ParenthesizedExpression(self.parenthesized_expression(span, expression).into())
    }
    #[inline]
    pub fn expr_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> Expr {
        Expr::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        )
    }
    #[inline]
    pub fn expr_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> Expr {
        Expr::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        )
    }
    #[inline]
    pub fn expr_import_expression(
        &mut self,
        span: Span,
        source: Expr,
        options: Option<Expr>,
        phase: Option<ImportPhase>,
        sync: bool,
    ) -> Expr {
        Expr::ImportExpression(
            self.import_expression(span, source, options, phase, sync)
                .into(),
        )
    }
    #[inline]
    pub fn expr_await_expression(&mut self, span: Span, argument: Expr) -> Expr {
        Expr::AwaitExpression(self.await_expression(span, argument).into())
    }
    #[inline]
    pub fn expr_yield_expression(
        &mut self,
        span: Span,
        argument: Option<Expr>,
        delegate: bool,
    ) -> Expr {
        Expr::YieldExpression(self.yield_expression(span, argument, delegate).into())
    }
    #[inline]
    pub fn expr_private_identifier(&mut self, span: Span, name: AstUtf8) -> Expr {
        Expr::PrivateIdentifier(self.private_identifier(span, name).into())
    }
    #[inline]
    pub fn expr_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> Expr {
        Expr::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        )
    }
    #[inline]
    pub fn expr_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> Expr {
        Expr::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        )
    }
    #[inline]
    pub fn expr_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> Expr {
        Expr::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        )
    }
    #[inline]
    pub fn expr_ts_non_null_expression(&mut self, span: Span, expression: Expr) -> Expr {
        Expr::TsNonNullExpression(self.ts_non_null_expression(span, expression).into())
    }
    #[inline]
    pub fn expr_ts_instantiation_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_arguments: TsTypeParameterInstantiation,
    ) -> Expr {
        Expr::TsInstantiationExpression(
            self.ts_instantiation_expression(span, expression, type_arguments)
                .into(),
        )
    }
    #[inline]
    pub fn expr_jsx_element(
        &mut self,
        span: Span,
        opening_element: JsxOpeningElement,
        children: SubRange<JsxChild>,
        closing_element: Option<JsxClosingElement>,
    ) -> Expr {
        Expr::JsxElement(
            self.jsx_element(span, opening_element, children, closing_element)
                .into(),
        )
    }
    #[inline]
    pub fn expr_jsx_fragment(
        &mut self,
        span: Span,
        opening_fragment: JsxOpeningFragment,
        children: SubRange<JsxChild>,
        closing_fragment: JsxClosingFragment,
    ) -> Expr {
        Expr::JsxFragment(
            self.jsx_fragment(span, opening_fragment, children, closing_fragment)
                .into(),
        )
    }
    #[inline]
    pub fn binding_pattern_binding_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> BindingPattern {
        BindingPattern::BindingIdentifier(self.binding_identifier(span, name).into())
    }
    #[inline]
    pub fn binding_pattern_simple_assignment_target_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> BindingPattern {
        BindingPattern::SimpleAssignmentTarget(SimpleAssignmentTarget::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn binding_pattern_simple_assignment_target_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> BindingPattern {
        BindingPattern::SimpleAssignmentTarget(SimpleAssignmentTarget::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        ))
    }
    #[inline]
    pub fn binding_pattern_simple_assignment_target_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> BindingPattern {
        BindingPattern::SimpleAssignmentTarget(SimpleAssignmentTarget::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn binding_pattern_simple_assignment_target_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> BindingPattern {
        BindingPattern::SimpleAssignmentTarget(SimpleAssignmentTarget::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn binding_pattern_simple_assignment_target_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> BindingPattern {
        BindingPattern::SimpleAssignmentTarget(SimpleAssignmentTarget::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        ))
    }
    #[inline]
    pub fn binding_pattern_simple_assignment_target_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> BindingPattern {
        BindingPattern::SimpleAssignmentTarget(SimpleAssignmentTarget::TsNonNullExpression(
            self.ts_non_null_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn binding_pattern_assignment_pattern(
        &mut self,
        span: Span,
        left: BindingPattern,
        right: Expr,
    ) -> BindingPattern {
        BindingPattern::AssignmentPattern(self.assignment_pattern(span, left, right).into())
    }
    #[inline]
    pub fn binding_pattern_binding_rest_element(
        &mut self,
        span: Span,
        argument: BindingPattern,
    ) -> BindingPattern {
        BindingPattern::BindingRestElement(self.binding_rest_element(span, argument).into())
    }
    #[inline]
    pub fn binding_pattern_array_pattern(
        &mut self,
        span: Span,
        elements: SubRange<Option<BindingPattern>>,
        rest: Option<BindingRestElement>,
    ) -> BindingPattern {
        BindingPattern::ArrayPattern(self.array_pattern(span, elements, rest).into())
    }
    #[inline]
    pub fn binding_pattern_object_pattern(
        &mut self,
        span: Span,
        properties: SubRange<BindingProperty>,
        rest: Option<BindingRestElement>,
    ) -> BindingPattern {
        BindingPattern::ObjectPattern(self.object_pattern(span, properties, rest).into())
    }
    #[inline]
    pub fn assignment_target_simple_assignment_target_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> AssignmentTarget {
        AssignmentTarget::SimpleAssignmentTarget(SimpleAssignmentTarget::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn assignment_target_simple_assignment_target_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> AssignmentTarget {
        AssignmentTarget::SimpleAssignmentTarget(SimpleAssignmentTarget::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        ))
    }
    #[inline]
    pub fn assignment_target_simple_assignment_target_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> AssignmentTarget {
        AssignmentTarget::SimpleAssignmentTarget(SimpleAssignmentTarget::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn assignment_target_simple_assignment_target_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> AssignmentTarget {
        AssignmentTarget::SimpleAssignmentTarget(SimpleAssignmentTarget::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn assignment_target_simple_assignment_target_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> AssignmentTarget {
        AssignmentTarget::SimpleAssignmentTarget(SimpleAssignmentTarget::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        ))
    }
    #[inline]
    pub fn assignment_target_simple_assignment_target_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> AssignmentTarget {
        AssignmentTarget::SimpleAssignmentTarget(SimpleAssignmentTarget::TsNonNullExpression(
            self.ts_non_null_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn assignment_target_array_pattern(
        &mut self,
        span: Span,
        elements: SubRange<Option<BindingPattern>>,
        rest: Option<BindingRestElement>,
    ) -> AssignmentTarget {
        AssignmentTarget::ArrayAssignmentTarget(self.array_pattern(span, elements, rest).into())
    }
    #[inline]
    pub fn assignment_target_object_pattern(
        &mut self,
        span: Span,
        properties: SubRange<BindingProperty>,
        rest: Option<BindingRestElement>,
    ) -> AssignmentTarget {
        AssignmentTarget::ObjectAssignmentTarget(self.object_pattern(span, properties, rest).into())
    }
    #[inline]
    pub fn simple_assignment_target_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> SimpleAssignmentTarget {
        SimpleAssignmentTarget::IdentifierReference(self.identifier_reference(span, name).into())
    }
    #[inline]
    pub fn simple_assignment_target_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> SimpleAssignmentTarget {
        SimpleAssignmentTarget::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        )
    }
    #[inline]
    pub fn simple_assignment_target_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> SimpleAssignmentTarget {
        SimpleAssignmentTarget::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        )
    }
    #[inline]
    pub fn simple_assignment_target_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> SimpleAssignmentTarget {
        SimpleAssignmentTarget::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        )
    }
    #[inline]
    pub fn simple_assignment_target_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> SimpleAssignmentTarget {
        SimpleAssignmentTarget::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        )
    }
    #[inline]
    pub fn simple_assignment_target_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> SimpleAssignmentTarget {
        SimpleAssignmentTarget::TsNonNullExpression(
            self.ts_non_null_expression(span, expression).into(),
        )
    }
    #[inline]
    pub fn property_key_identifier_name(&mut self, span: Span, name: AstUtf8) -> PropertyKey {
        PropertyKey::IdentifierName(self.identifier_name(span, name).into())
    }
    #[inline]
    pub fn property_key_expr_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_this_expression(&mut self, span: Span) -> PropertyKey {
        PropertyKey::Expr(Expr::ThisExpression(self.this_expression(span).into()))
    }
    #[inline]
    pub fn property_key_expr_super(&mut self, span: Span) -> PropertyKey {
        PropertyKey::Expr(Expr::Super(self.super_(span).into()))
    }
    #[inline]
    pub fn property_key_expr_meta_property(
        &mut self,
        span: Span,
        meta: IdentifierName,
        property: IdentifierName,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::MetaProperty(
            self.meta_property(span, meta, property).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::StringLiteral(
            self.string_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_numeric_literal(
        &mut self,
        span: Span,
        value: f64,
        raw: Option<AstUtf8>,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::NumericLiteral(
            self.numeric_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_big_int_literal(&mut self, span: Span, raw: AstUtf8) -> PropertyKey {
        PropertyKey::Expr(Expr::BigIntLiteral(self.big_int_literal(span, raw).into()))
    }
    #[inline]
    pub fn property_key_expr_boolean_literal(&mut self, span: Span, value: bool) -> PropertyKey {
        PropertyKey::Expr(Expr::BooleanLiteral(
            self.boolean_literal(span, value).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_null_literal(&mut self, span: Span) -> PropertyKey {
        PropertyKey::Expr(Expr::NullLiteral(self.null_literal(span).into()))
    }
    #[inline]
    pub fn property_key_expr_reg_exp_literal(
        &mut self,
        span: Span,
        pattern: AstUtf8,
        flags: AstUtf8,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::RegExpLiteral(
            self.reg_exp_literal(span, pattern, flags).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_template_literal(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        expressions: SubRange<Expr>,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::TemplateLiteral(
            self.template_literal(span, quasis, expressions).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_binary_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: BinaryOperator,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::BinaryExpression(
            self.binary_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_logical_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: LogicalOperator,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::LogicalExpression(
            self.logical_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_unary_expression(
        &mut self,
        span: Span,
        argument: Expr,
        operator: UnaryOperator,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::UnaryExpression(
            self.unary_expression(span, argument, operator).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_update_expression(
        &mut self,
        span: Span,
        argument: SimpleAssignmentTarget,
        operator: UpdateOperator,
        prefix: bool,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::UpdateExpression(
            self.update_expression(span, argument, operator, prefix)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_assignment_expression(
        &mut self,
        span: Span,
        left: AssignmentTarget,
        right: Expr,
        operator: AssignmentOperator,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::AssignmentExpression(
            self.assignment_expression(span, left, right, operator)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_conditional_expression(
        &mut self,
        span: Span,
        test: Expr,
        consequent: Expr,
        alternate: Expr,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::ConditionalExpression(
            self.conditional_expression(span, test, consequent, alternate)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_sequence_expression(
        &mut self,
        span: Span,
        expressions: SubRange<Expr>,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::SequenceExpression(
            self.sequence_expression(span, expressions).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_call_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
        optional: bool,
        pure: bool,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::CallExpression(
            self.call_expression(span, callee, type_arguments, arguments, optional, pure)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_chain_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::ChainExpression(
            self.chain_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_new_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::NewExpression(
            self.new_expression(span, callee, type_arguments, arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_tagged_template_expression(
        &mut self,
        span: Span,
        tag: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        quasi: TemplateLiteral,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::TaggedTemplateExpression(
            self.tagged_template_expression(span, tag, type_arguments, quasi)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_arrow_function_expression(
        &mut self,
        span: Span,
        expression: bool,
        r#async: bool,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: ArrowFunctionBody,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::ArrowFunctionExpression(
            self.arrow_function_expression(
                span,
                expression,
                r#async,
                type_parameters,
                params,
                return_type,
                body,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_array_expression(
        &mut self,
        span: Span,
        elements: SubRange<Option<Argument>>,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::ArrayExpression(
            self.array_expression(span, elements).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_object_expression(
        &mut self,
        span: Span,
        properties: SubRange<ObjectPropertyKind>,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::ObjectExpression(
            self.object_expression(span, properties).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_parenthesized_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::ParenthesizedExpression(
            self.parenthesized_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_import_expression(
        &mut self,
        span: Span,
        source: Expr,
        options: Option<Expr>,
        phase: Option<ImportPhase>,
        sync: bool,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::ImportExpression(
            self.import_expression(span, source, options, phase, sync)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_await_expression(
        &mut self,
        span: Span,
        argument: Expr,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::AwaitExpression(
            self.await_expression(span, argument).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_yield_expression(
        &mut self,
        span: Span,
        argument: Option<Expr>,
        delegate: bool,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::YieldExpression(
            self.yield_expression(span, argument, delegate).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_private_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::PrivateIdentifier(
            self.private_identifier(span, name).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::TsNonNullExpression(
            self.ts_non_null_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_ts_instantiation_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_arguments: TsTypeParameterInstantiation,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::TsInstantiationExpression(
            self.ts_instantiation_expression(span, expression, type_arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_jsx_element(
        &mut self,
        span: Span,
        opening_element: JsxOpeningElement,
        children: SubRange<JsxChild>,
        closing_element: Option<JsxClosingElement>,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::JsxElement(
            self.jsx_element(span, opening_element, children, closing_element)
                .into(),
        ))
    }
    #[inline]
    pub fn property_key_expr_jsx_fragment(
        &mut self,
        span: Span,
        opening_fragment: JsxOpeningFragment,
        children: SubRange<JsxChild>,
        closing_fragment: JsxClosingFragment,
    ) -> PropertyKey {
        PropertyKey::Expr(Expr::JsxFragment(
            self.jsx_fragment(span, opening_fragment, children, closing_fragment)
                .into(),
        ))
    }
    #[inline]
    pub fn module_export_name_identifier_name(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> ModuleExportName {
        ModuleExportName::IdentifierName(self.identifier_name(span, name).into())
    }
    #[inline]
    pub fn module_export_name_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> ModuleExportName {
        ModuleExportName::StringLiteral(self.string_literal(span, value, raw).into())
    }
    #[inline]
    pub fn argument_expr_identifier_reference(&mut self, span: Span, name: AstUtf8) -> Argument {
        Argument::Expr(Expr::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_this_expression(&mut self, span: Span) -> Argument {
        Argument::Expr(Expr::ThisExpression(self.this_expression(span).into()))
    }
    #[inline]
    pub fn argument_expr_super(&mut self, span: Span) -> Argument {
        Argument::Expr(Expr::Super(self.super_(span).into()))
    }
    #[inline]
    pub fn argument_expr_meta_property(
        &mut self,
        span: Span,
        meta: IdentifierName,
        property: IdentifierName,
    ) -> Argument {
        Argument::Expr(Expr::MetaProperty(
            self.meta_property(span, meta, property).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> Argument {
        Argument::Expr(Expr::StringLiteral(
            self.string_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_numeric_literal(
        &mut self,
        span: Span,
        value: f64,
        raw: Option<AstUtf8>,
    ) -> Argument {
        Argument::Expr(Expr::NumericLiteral(
            self.numeric_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_big_int_literal(&mut self, span: Span, raw: AstUtf8) -> Argument {
        Argument::Expr(Expr::BigIntLiteral(self.big_int_literal(span, raw).into()))
    }
    #[inline]
    pub fn argument_expr_boolean_literal(&mut self, span: Span, value: bool) -> Argument {
        Argument::Expr(Expr::BooleanLiteral(
            self.boolean_literal(span, value).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_null_literal(&mut self, span: Span) -> Argument {
        Argument::Expr(Expr::NullLiteral(self.null_literal(span).into()))
    }
    #[inline]
    pub fn argument_expr_reg_exp_literal(
        &mut self,
        span: Span,
        pattern: AstUtf8,
        flags: AstUtf8,
    ) -> Argument {
        Argument::Expr(Expr::RegExpLiteral(
            self.reg_exp_literal(span, pattern, flags).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_template_literal(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        expressions: SubRange<Expr>,
    ) -> Argument {
        Argument::Expr(Expr::TemplateLiteral(
            self.template_literal(span, quasis, expressions).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_binary_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: BinaryOperator,
    ) -> Argument {
        Argument::Expr(Expr::BinaryExpression(
            self.binary_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_logical_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: LogicalOperator,
    ) -> Argument {
        Argument::Expr(Expr::LogicalExpression(
            self.logical_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_unary_expression(
        &mut self,
        span: Span,
        argument: Expr,
        operator: UnaryOperator,
    ) -> Argument {
        Argument::Expr(Expr::UnaryExpression(
            self.unary_expression(span, argument, operator).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_update_expression(
        &mut self,
        span: Span,
        argument: SimpleAssignmentTarget,
        operator: UpdateOperator,
        prefix: bool,
    ) -> Argument {
        Argument::Expr(Expr::UpdateExpression(
            self.update_expression(span, argument, operator, prefix)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_assignment_expression(
        &mut self,
        span: Span,
        left: AssignmentTarget,
        right: Expr,
        operator: AssignmentOperator,
    ) -> Argument {
        Argument::Expr(Expr::AssignmentExpression(
            self.assignment_expression(span, left, right, operator)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_conditional_expression(
        &mut self,
        span: Span,
        test: Expr,
        consequent: Expr,
        alternate: Expr,
    ) -> Argument {
        Argument::Expr(Expr::ConditionalExpression(
            self.conditional_expression(span, test, consequent, alternate)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_sequence_expression(
        &mut self,
        span: Span,
        expressions: SubRange<Expr>,
    ) -> Argument {
        Argument::Expr(Expr::SequenceExpression(
            self.sequence_expression(span, expressions).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> Argument {
        Argument::Expr(Expr::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_call_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
        optional: bool,
        pure: bool,
    ) -> Argument {
        Argument::Expr(Expr::CallExpression(
            self.call_expression(span, callee, type_arguments, arguments, optional, pure)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_chain_expression(&mut self, span: Span, expression: Expr) -> Argument {
        Argument::Expr(Expr::ChainExpression(
            self.chain_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_new_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
    ) -> Argument {
        Argument::Expr(Expr::NewExpression(
            self.new_expression(span, callee, type_arguments, arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_tagged_template_expression(
        &mut self,
        span: Span,
        tag: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        quasi: TemplateLiteral,
    ) -> Argument {
        Argument::Expr(Expr::TaggedTemplateExpression(
            self.tagged_template_expression(span, tag, type_arguments, quasi)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_arrow_function_expression(
        &mut self,
        span: Span,
        expression: bool,
        r#async: bool,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: ArrowFunctionBody,
    ) -> Argument {
        Argument::Expr(Expr::ArrowFunctionExpression(
            self.arrow_function_expression(
                span,
                expression,
                r#async,
                type_parameters,
                params,
                return_type,
                body,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_array_expression(
        &mut self,
        span: Span,
        elements: SubRange<Option<Argument>>,
    ) -> Argument {
        Argument::Expr(Expr::ArrayExpression(
            self.array_expression(span, elements).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_object_expression(
        &mut self,
        span: Span,
        properties: SubRange<ObjectPropertyKind>,
    ) -> Argument {
        Argument::Expr(Expr::ObjectExpression(
            self.object_expression(span, properties).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_parenthesized_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> Argument {
        Argument::Expr(Expr::ParenthesizedExpression(
            self.parenthesized_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> Argument {
        Argument::Expr(Expr::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> Argument {
        Argument::Expr(Expr::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_import_expression(
        &mut self,
        span: Span,
        source: Expr,
        options: Option<Expr>,
        phase: Option<ImportPhase>,
        sync: bool,
    ) -> Argument {
        Argument::Expr(Expr::ImportExpression(
            self.import_expression(span, source, options, phase, sync)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_await_expression(&mut self, span: Span, argument: Expr) -> Argument {
        Argument::Expr(Expr::AwaitExpression(
            self.await_expression(span, argument).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_yield_expression(
        &mut self,
        span: Span,
        argument: Option<Expr>,
        delegate: bool,
    ) -> Argument {
        Argument::Expr(Expr::YieldExpression(
            self.yield_expression(span, argument, delegate).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_private_identifier(&mut self, span: Span, name: AstUtf8) -> Argument {
        Argument::Expr(Expr::PrivateIdentifier(
            self.private_identifier(span, name).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> Argument {
        Argument::Expr(Expr::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> Argument {
        Argument::Expr(Expr::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> Argument {
        Argument::Expr(Expr::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> Argument {
        Argument::Expr(Expr::TsNonNullExpression(
            self.ts_non_null_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn argument_expr_ts_instantiation_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_arguments: TsTypeParameterInstantiation,
    ) -> Argument {
        Argument::Expr(Expr::TsInstantiationExpression(
            self.ts_instantiation_expression(span, expression, type_arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_jsx_element(
        &mut self,
        span: Span,
        opening_element: JsxOpeningElement,
        children: SubRange<JsxChild>,
        closing_element: Option<JsxClosingElement>,
    ) -> Argument {
        Argument::Expr(Expr::JsxElement(
            self.jsx_element(span, opening_element, children, closing_element)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_expr_jsx_fragment(
        &mut self,
        span: Span,
        opening_fragment: JsxOpeningFragment,
        children: SubRange<JsxChild>,
        closing_fragment: JsxClosingFragment,
    ) -> Argument {
        Argument::Expr(Expr::JsxFragment(
            self.jsx_fragment(span, opening_fragment, children, closing_fragment)
                .into(),
        ))
    }
    #[inline]
    pub fn argument_spread_element(&mut self, span: Span, argument: Expr) -> Argument {
        Argument::SpreadElement(self.spread_element(span, argument).into())
    }
    #[inline]
    pub fn object_property_kind_object_property(
        &mut self,
        span: Span,
        key: PropertyKey,
        value: Expr,
        kind: PropertyKind,
        method: bool,
        shorthand: bool,
        computed: bool,
    ) -> ObjectPropertyKind {
        ObjectPropertyKind::ObjectProperty(
            self.object_property(span, key, value, kind, method, shorthand, computed)
                .into(),
        )
    }
    #[inline]
    pub fn object_property_kind_spread_element(
        &mut self,
        span: Span,
        argument: Expr,
    ) -> ObjectPropertyKind {
        ObjectPropertyKind::SpreadElement(self.spread_element(span, argument).into())
    }
    #[inline]
    pub fn for_statement_init_variable_declaration(
        &mut self,
        span: Span,
        kind: VariableKind,
        declarators: SubRange<VariableDeclarator>,
        declare: bool,
    ) -> ForStatementInit {
        ForStatementInit::VariableDeclaration(
            self.variable_declaration(span, kind, declarators, declare)
                .into(),
        )
    }
    #[inline]
    pub fn for_statement_init_expr_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_this_expression(&mut self, span: Span) -> ForStatementInit {
        ForStatementInit::Expr(Expr::ThisExpression(self.this_expression(span).into()))
    }
    #[inline]
    pub fn for_statement_init_expr_super(&mut self, span: Span) -> ForStatementInit {
        ForStatementInit::Expr(Expr::Super(self.super_(span).into()))
    }
    #[inline]
    pub fn for_statement_init_expr_meta_property(
        &mut self,
        span: Span,
        meta: IdentifierName,
        property: IdentifierName,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::MetaProperty(
            self.meta_property(span, meta, property).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::StringLiteral(
            self.string_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_numeric_literal(
        &mut self,
        span: Span,
        value: f64,
        raw: Option<AstUtf8>,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::NumericLiteral(
            self.numeric_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_big_int_literal(
        &mut self,
        span: Span,
        raw: AstUtf8,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::BigIntLiteral(self.big_int_literal(span, raw).into()))
    }
    #[inline]
    pub fn for_statement_init_expr_boolean_literal(
        &mut self,
        span: Span,
        value: bool,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::BooleanLiteral(
            self.boolean_literal(span, value).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_null_literal(&mut self, span: Span) -> ForStatementInit {
        ForStatementInit::Expr(Expr::NullLiteral(self.null_literal(span).into()))
    }
    #[inline]
    pub fn for_statement_init_expr_reg_exp_literal(
        &mut self,
        span: Span,
        pattern: AstUtf8,
        flags: AstUtf8,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::RegExpLiteral(
            self.reg_exp_literal(span, pattern, flags).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_template_literal(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        expressions: SubRange<Expr>,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::TemplateLiteral(
            self.template_literal(span, quasis, expressions).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_binary_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: BinaryOperator,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::BinaryExpression(
            self.binary_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_logical_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: LogicalOperator,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::LogicalExpression(
            self.logical_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_unary_expression(
        &mut self,
        span: Span,
        argument: Expr,
        operator: UnaryOperator,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::UnaryExpression(
            self.unary_expression(span, argument, operator).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_update_expression(
        &mut self,
        span: Span,
        argument: SimpleAssignmentTarget,
        operator: UpdateOperator,
        prefix: bool,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::UpdateExpression(
            self.update_expression(span, argument, operator, prefix)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_assignment_expression(
        &mut self,
        span: Span,
        left: AssignmentTarget,
        right: Expr,
        operator: AssignmentOperator,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::AssignmentExpression(
            self.assignment_expression(span, left, right, operator)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_conditional_expression(
        &mut self,
        span: Span,
        test: Expr,
        consequent: Expr,
        alternate: Expr,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::ConditionalExpression(
            self.conditional_expression(span, test, consequent, alternate)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_sequence_expression(
        &mut self,
        span: Span,
        expressions: SubRange<Expr>,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::SequenceExpression(
            self.sequence_expression(span, expressions).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_call_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
        optional: bool,
        pure: bool,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::CallExpression(
            self.call_expression(span, callee, type_arguments, arguments, optional, pure)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_chain_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::ChainExpression(
            self.chain_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_new_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::NewExpression(
            self.new_expression(span, callee, type_arguments, arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_tagged_template_expression(
        &mut self,
        span: Span,
        tag: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        quasi: TemplateLiteral,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::TaggedTemplateExpression(
            self.tagged_template_expression(span, tag, type_arguments, quasi)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_arrow_function_expression(
        &mut self,
        span: Span,
        expression: bool,
        r#async: bool,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: ArrowFunctionBody,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::ArrowFunctionExpression(
            self.arrow_function_expression(
                span,
                expression,
                r#async,
                type_parameters,
                params,
                return_type,
                body,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_array_expression(
        &mut self,
        span: Span,
        elements: SubRange<Option<Argument>>,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::ArrayExpression(
            self.array_expression(span, elements).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_object_expression(
        &mut self,
        span: Span,
        properties: SubRange<ObjectPropertyKind>,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::ObjectExpression(
            self.object_expression(span, properties).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_parenthesized_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::ParenthesizedExpression(
            self.parenthesized_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_import_expression(
        &mut self,
        span: Span,
        source: Expr,
        options: Option<Expr>,
        phase: Option<ImportPhase>,
        sync: bool,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::ImportExpression(
            self.import_expression(span, source, options, phase, sync)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_await_expression(
        &mut self,
        span: Span,
        argument: Expr,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::AwaitExpression(
            self.await_expression(span, argument).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_yield_expression(
        &mut self,
        span: Span,
        argument: Option<Expr>,
        delegate: bool,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::YieldExpression(
            self.yield_expression(span, argument, delegate).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_private_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::PrivateIdentifier(
            self.private_identifier(span, name).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::TsNonNullExpression(
            self.ts_non_null_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_ts_instantiation_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_arguments: TsTypeParameterInstantiation,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::TsInstantiationExpression(
            self.ts_instantiation_expression(span, expression, type_arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_jsx_element(
        &mut self,
        span: Span,
        opening_element: JsxOpeningElement,
        children: SubRange<JsxChild>,
        closing_element: Option<JsxClosingElement>,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::JsxElement(
            self.jsx_element(span, opening_element, children, closing_element)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_init_expr_jsx_fragment(
        &mut self,
        span: Span,
        opening_fragment: JsxOpeningFragment,
        children: SubRange<JsxChild>,
        closing_fragment: JsxClosingFragment,
    ) -> ForStatementInit {
        ForStatementInit::Expr(Expr::JsxFragment(
            self.jsx_fragment(span, opening_fragment, children, closing_fragment)
                .into(),
        ))
    }
    #[inline]
    pub fn for_statement_left_variable_declaration(
        &mut self,
        span: Span,
        kind: VariableKind,
        declarators: SubRange<VariableDeclarator>,
        declare: bool,
    ) -> ForStatementLeft {
        ForStatementLeft::VariableDeclaration(
            self.variable_declaration(span, kind, declarators, declare)
                .into(),
        )
    }
    #[inline]
    pub fn for_statement_left_assignment_target_simple_assignment_target_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> ForStatementLeft {
        ForStatementLeft::AssignmentTarget(AssignmentTarget::SimpleAssignmentTarget(
            SimpleAssignmentTarget::IdentifierReference(
                self.identifier_reference(span, name).into(),
            ),
        ))
    }
    #[inline]
    pub fn for_statement_left_assignment_target_simple_assignment_target_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> ForStatementLeft {
        ForStatementLeft::AssignmentTarget(AssignmentTarget::SimpleAssignmentTarget(
            SimpleAssignmentTarget::MemberExpression(
                self.member_expression(span, object, property, computed, optional)
                    .into(),
            ),
        ))
    }
    #[inline]
    pub fn for_statement_left_assignment_target_simple_assignment_target_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> ForStatementLeft {
        ForStatementLeft::AssignmentTarget(AssignmentTarget::SimpleAssignmentTarget(
            SimpleAssignmentTarget::TsAsExpression(
                self.ts_as_expression(span, expression, type_annotation)
                    .into(),
            ),
        ))
    }
    #[inline]
    pub fn for_statement_left_assignment_target_simple_assignment_target_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> ForStatementLeft {
        ForStatementLeft::AssignmentTarget(AssignmentTarget::SimpleAssignmentTarget(
            SimpleAssignmentTarget::TsSatisfiesExpression(
                self.ts_satisfies_expression(span, expression, type_annotation)
                    .into(),
            ),
        ))
    }
    #[inline]
    pub fn for_statement_left_assignment_target_simple_assignment_target_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> ForStatementLeft {
        ForStatementLeft::AssignmentTarget(AssignmentTarget::SimpleAssignmentTarget(
            SimpleAssignmentTarget::TsTypeAssertion(
                self.ts_type_assertion(span, type_annotation, expression)
                    .into(),
            ),
        ))
    }
    #[inline]
    pub fn for_statement_left_assignment_target_simple_assignment_target_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ForStatementLeft {
        ForStatementLeft::AssignmentTarget(AssignmentTarget::SimpleAssignmentTarget(
            SimpleAssignmentTarget::TsNonNullExpression(
                self.ts_non_null_expression(span, expression).into(),
            ),
        ))
    }
    #[inline]
    pub fn for_statement_left_assignment_target_array_pattern(
        &mut self,
        span: Span,
        elements: SubRange<Option<BindingPattern>>,
        rest: Option<BindingRestElement>,
    ) -> ForStatementLeft {
        ForStatementLeft::AssignmentTarget(AssignmentTarget::ArrayAssignmentTarget(
            self.array_pattern(span, elements, rest).into(),
        ))
    }
    #[inline]
    pub fn for_statement_left_assignment_target_object_pattern(
        &mut self,
        span: Span,
        properties: SubRange<BindingProperty>,
        rest: Option<BindingRestElement>,
    ) -> ForStatementLeft {
        ForStatementLeft::AssignmentTarget(AssignmentTarget::ObjectAssignmentTarget(
            self.object_pattern(span, properties, rest).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_function_body(
        &mut self,
        span: Span,
        directives: SubRange<Directive>,
        body: SubRange<Stmt>,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::FunctionBody(self.function_body(span, directives, body).into())
    }
    #[inline]
    pub fn arrow_function_body_expr_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_this_expression(&mut self, span: Span) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::ThisExpression(self.this_expression(span).into()))
    }
    #[inline]
    pub fn arrow_function_body_expr_super(&mut self, span: Span) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::Super(self.super_(span).into()))
    }
    #[inline]
    pub fn arrow_function_body_expr_meta_property(
        &mut self,
        span: Span,
        meta: IdentifierName,
        property: IdentifierName,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::MetaProperty(
            self.meta_property(span, meta, property).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::StringLiteral(
            self.string_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_numeric_literal(
        &mut self,
        span: Span,
        value: f64,
        raw: Option<AstUtf8>,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::NumericLiteral(
            self.numeric_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_big_int_literal(
        &mut self,
        span: Span,
        raw: AstUtf8,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::BigIntLiteral(self.big_int_literal(span, raw).into()))
    }
    #[inline]
    pub fn arrow_function_body_expr_boolean_literal(
        &mut self,
        span: Span,
        value: bool,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::BooleanLiteral(
            self.boolean_literal(span, value).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_null_literal(&mut self, span: Span) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::NullLiteral(self.null_literal(span).into()))
    }
    #[inline]
    pub fn arrow_function_body_expr_reg_exp_literal(
        &mut self,
        span: Span,
        pattern: AstUtf8,
        flags: AstUtf8,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::RegExpLiteral(
            self.reg_exp_literal(span, pattern, flags).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_template_literal(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        expressions: SubRange<Expr>,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::TemplateLiteral(
            self.template_literal(span, quasis, expressions).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_binary_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: BinaryOperator,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::BinaryExpression(
            self.binary_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_logical_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: LogicalOperator,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::LogicalExpression(
            self.logical_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_unary_expression(
        &mut self,
        span: Span,
        argument: Expr,
        operator: UnaryOperator,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::UnaryExpression(
            self.unary_expression(span, argument, operator).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_update_expression(
        &mut self,
        span: Span,
        argument: SimpleAssignmentTarget,
        operator: UpdateOperator,
        prefix: bool,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::UpdateExpression(
            self.update_expression(span, argument, operator, prefix)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_assignment_expression(
        &mut self,
        span: Span,
        left: AssignmentTarget,
        right: Expr,
        operator: AssignmentOperator,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::AssignmentExpression(
            self.assignment_expression(span, left, right, operator)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_conditional_expression(
        &mut self,
        span: Span,
        test: Expr,
        consequent: Expr,
        alternate: Expr,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::ConditionalExpression(
            self.conditional_expression(span, test, consequent, alternate)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_sequence_expression(
        &mut self,
        span: Span,
        expressions: SubRange<Expr>,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::SequenceExpression(
            self.sequence_expression(span, expressions).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_call_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
        optional: bool,
        pure: bool,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::CallExpression(
            self.call_expression(span, callee, type_arguments, arguments, optional, pure)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_chain_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::ChainExpression(
            self.chain_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_new_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::NewExpression(
            self.new_expression(span, callee, type_arguments, arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_tagged_template_expression(
        &mut self,
        span: Span,
        tag: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        quasi: TemplateLiteral,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::TaggedTemplateExpression(
            self.tagged_template_expression(span, tag, type_arguments, quasi)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_arrow_function_expression(
        &mut self,
        span: Span,
        expression: bool,
        r#async: bool,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: ArrowFunctionBody,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::ArrowFunctionExpression(
            self.arrow_function_expression(
                span,
                expression,
                r#async,
                type_parameters,
                params,
                return_type,
                body,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_array_expression(
        &mut self,
        span: Span,
        elements: SubRange<Option<Argument>>,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::ArrayExpression(
            self.array_expression(span, elements).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_object_expression(
        &mut self,
        span: Span,
        properties: SubRange<ObjectPropertyKind>,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::ObjectExpression(
            self.object_expression(span, properties).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_parenthesized_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::ParenthesizedExpression(
            self.parenthesized_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_import_expression(
        &mut self,
        span: Span,
        source: Expr,
        options: Option<Expr>,
        phase: Option<ImportPhase>,
        sync: bool,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::ImportExpression(
            self.import_expression(span, source, options, phase, sync)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_await_expression(
        &mut self,
        span: Span,
        argument: Expr,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::AwaitExpression(
            self.await_expression(span, argument).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_yield_expression(
        &mut self,
        span: Span,
        argument: Option<Expr>,
        delegate: bool,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::YieldExpression(
            self.yield_expression(span, argument, delegate).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_private_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::PrivateIdentifier(
            self.private_identifier(span, name).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::TsNonNullExpression(
            self.ts_non_null_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_ts_instantiation_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_arguments: TsTypeParameterInstantiation,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::TsInstantiationExpression(
            self.ts_instantiation_expression(span, expression, type_arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_jsx_element(
        &mut self,
        span: Span,
        opening_element: JsxOpeningElement,
        children: SubRange<JsxChild>,
        closing_element: Option<JsxClosingElement>,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::JsxElement(
            self.jsx_element(span, opening_element, children, closing_element)
                .into(),
        ))
    }
    #[inline]
    pub fn arrow_function_body_expr_jsx_fragment(
        &mut self,
        span: Span,
        opening_fragment: JsxOpeningFragment,
        children: SubRange<JsxChild>,
        closing_fragment: JsxClosingFragment,
    ) -> ArrowFunctionBody {
        ArrowFunctionBody::Expr(Expr::JsxFragment(
            self.jsx_fragment(span, opening_fragment, children, closing_fragment)
                .into(),
        ))
    }
    #[inline]
    pub fn formal_parameter_item_formal_parameter(
        &mut self,
        span: Span,
        decorators: SubRange<Decorator>,
        pattern: FormalParameterPattern,
        type_annotation: Option<TsTypeAnnotation>,
        initializer: Option<Expr>,
        optional: bool,
    ) -> FormalParameterItem {
        FormalParameterItem::FormalParameter(
            self.formal_parameter(
                span,
                decorators,
                pattern,
                type_annotation,
                initializer,
                optional,
            )
            .into(),
        )
    }
    #[inline]
    pub fn formal_parameter_item_ts_parameter_property(
        &mut self,
        span: Span,
        decorators: SubRange<Decorator>,
        parameter: FormalParameter,
        r#override: bool,
        readonly: bool,
        accessibility: Accessibility,
    ) -> FormalParameterItem {
        FormalParameterItem::TsParameterProperty(
            self.ts_parameter_property(
                span,
                decorators,
                parameter,
                r#override,
                readonly,
                accessibility,
            )
            .into(),
        )
    }
    #[inline]
    pub fn formal_parameter_pattern_binding_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> FormalParameterPattern {
        FormalParameterPattern::BindingIdentifier(self.binding_identifier(span, name).into())
    }
    #[inline]
    pub fn formal_parameter_pattern_array_pattern(
        &mut self,
        span: Span,
        elements: SubRange<Option<BindingPattern>>,
        rest: Option<BindingRestElement>,
    ) -> FormalParameterPattern {
        FormalParameterPattern::ArrayPattern(self.array_pattern(span, elements, rest).into())
    }
    #[inline]
    pub fn formal_parameter_pattern_object_pattern(
        &mut self,
        span: Span,
        properties: SubRange<BindingProperty>,
        rest: Option<BindingRestElement>,
    ) -> FormalParameterPattern {
        FormalParameterPattern::ObjectPattern(self.object_pattern(span, properties, rest).into())
    }
    #[inline]
    pub fn class_element_method_definition(
        &mut self,
        span: Span,
        decorators: SubRange<Decorator>,
        key: PropertyKey,
        value: Function,
        kind: MethodDefinitionKind,
        computed: bool,
        r#static: bool,
        r#override: bool,
        optional: bool,
        r#abstract: bool,
        accessibility: Accessibility,
    ) -> ClassElement {
        ClassElement::MethodDefinition(
            self.method_definition(
                span,
                decorators,
                key,
                value,
                kind,
                computed,
                r#static,
                r#override,
                optional,
                r#abstract,
                accessibility,
            )
            .into(),
        )
    }
    #[inline]
    pub fn class_element_property_definition(
        &mut self,
        span: Span,
        decorators: SubRange<Decorator>,
        key: PropertyKey,
        type_annotation: Option<TsTypeAnnotation>,
        value: Option<Expr>,
        computed: bool,
        r#static: bool,
        accessor: bool,
        declare: bool,
        r#override: bool,
        optional: bool,
        definite: bool,
        readonly: bool,
        r#abstract: bool,
        accessibility: Accessibility,
    ) -> ClassElement {
        ClassElement::PropertyDefinition(
            self.property_definition(
                span,
                decorators,
                key,
                type_annotation,
                value,
                computed,
                r#static,
                accessor,
                declare,
                r#override,
                optional,
                definite,
                readonly,
                r#abstract,
                accessibility,
            )
            .into(),
        )
    }
    #[inline]
    pub fn class_element_static_block(&mut self, span: Span, body: SubRange<Stmt>) -> ClassElement {
        ClassElement::StaticBlock(self.static_block(span, body).into())
    }
    #[inline]
    pub fn class_element_ts_method_definition(
        &mut self,
        span: Span,
        decorators: SubRange<Decorator>,
        key: PropertyKey,
        value: TsFunction,
        kind: MethodDefinitionKind,
        computed: bool,
        r#static: bool,
        r#override: bool,
        optional: bool,
        r#abstract: bool,
        accessibility: Accessibility,
    ) -> ClassElement {
        ClassElement::TsMethodDefinition(
            self.ts_method_definition(
                span,
                decorators,
                key,
                value,
                kind,
                computed,
                r#static,
                r#override,
                optional,
                r#abstract,
                accessibility,
            )
            .into(),
        )
    }
    #[inline]
    pub fn class_element_ts_index_signature(
        &mut self,
        span: Span,
        parameters: SubRange<TsIndexSignatureParameter>,
        type_annotation: TsTypeAnnotation,
        readonly: bool,
        r#static: bool,
    ) -> ClassElement {
        ClassElement::TsIndexSignature(
            self.ts_index_signature(span, parameters, type_annotation, readonly, r#static)
                .into(),
        )
    }
    #[inline]
    pub fn import_declaration_specifier_import_specifier(
        &mut self,
        span: Span,
        imported: ModuleExportName,
        local: BindingIdentifier,
        import_kind: ImportOrExportKind,
    ) -> ImportDeclarationSpecifier {
        ImportDeclarationSpecifier::ImportSpecifier(
            self.import_specifier(span, imported, local, import_kind)
                .into(),
        )
    }
    #[inline]
    pub fn import_declaration_specifier_import_default_specifier(
        &mut self,
        span: Span,
        local: BindingIdentifier,
    ) -> ImportDeclarationSpecifier {
        ImportDeclarationSpecifier::ImportDefaultSpecifier(
            self.import_default_specifier(span, local).into(),
        )
    }
    #[inline]
    pub fn import_declaration_specifier_import_namespace_specifier(
        &mut self,
        span: Span,
        local: BindingIdentifier,
    ) -> ImportDeclarationSpecifier {
        ImportDeclarationSpecifier::ImportNamespaceSpecifier(
            self.import_namespace_specifier(span, local).into(),
        )
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_this_expression(
        &mut self,
        span: Span,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::ThisExpression(self.this_expression(span).into()))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_super(
        &mut self,
        span: Span,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::Super(self.super_(span).into()))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_meta_property(
        &mut self,
        span: Span,
        meta: IdentifierName,
        property: IdentifierName,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::MetaProperty(
            self.meta_property(span, meta, property).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::StringLiteral(
            self.string_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_numeric_literal(
        &mut self,
        span: Span,
        value: f64,
        raw: Option<AstUtf8>,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::NumericLiteral(
            self.numeric_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_big_int_literal(
        &mut self,
        span: Span,
        raw: AstUtf8,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::BigIntLiteral(
            self.big_int_literal(span, raw).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_boolean_literal(
        &mut self,
        span: Span,
        value: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::BooleanLiteral(
            self.boolean_literal(span, value).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_null_literal(
        &mut self,
        span: Span,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::NullLiteral(self.null_literal(span).into()))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_reg_exp_literal(
        &mut self,
        span: Span,
        pattern: AstUtf8,
        flags: AstUtf8,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::RegExpLiteral(
            self.reg_exp_literal(span, pattern, flags).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_template_literal(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        expressions: SubRange<Expr>,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::TemplateLiteral(
            self.template_literal(span, quasis, expressions).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_binary_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: BinaryOperator,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::BinaryExpression(
            self.binary_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_logical_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: LogicalOperator,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::LogicalExpression(
            self.logical_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_unary_expression(
        &mut self,
        span: Span,
        argument: Expr,
        operator: UnaryOperator,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::UnaryExpression(
            self.unary_expression(span, argument, operator).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_update_expression(
        &mut self,
        span: Span,
        argument: SimpleAssignmentTarget,
        operator: UpdateOperator,
        prefix: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::UpdateExpression(
            self.update_expression(span, argument, operator, prefix)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_assignment_expression(
        &mut self,
        span: Span,
        left: AssignmentTarget,
        right: Expr,
        operator: AssignmentOperator,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::AssignmentExpression(
            self.assignment_expression(span, left, right, operator)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_conditional_expression(
        &mut self,
        span: Span,
        test: Expr,
        consequent: Expr,
        alternate: Expr,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::ConditionalExpression(
            self.conditional_expression(span, test, consequent, alternate)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_sequence_expression(
        &mut self,
        span: Span,
        expressions: SubRange<Expr>,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::SequenceExpression(
            self.sequence_expression(span, expressions).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_call_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
        optional: bool,
        pure: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::CallExpression(
            self.call_expression(span, callee, type_arguments, arguments, optional, pure)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_chain_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::ChainExpression(
            self.chain_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_new_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::NewExpression(
            self.new_expression(span, callee, type_arguments, arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_tagged_template_expression(
        &mut self,
        span: Span,
        tag: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        quasi: TemplateLiteral,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::TaggedTemplateExpression(
            self.tagged_template_expression(span, tag, type_arguments, quasi)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_arrow_function_expression(
        &mut self,
        span: Span,
        expression: bool,
        r#async: bool,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: ArrowFunctionBody,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::ArrowFunctionExpression(
            self.arrow_function_expression(
                span,
                expression,
                r#async,
                type_parameters,
                params,
                return_type,
                body,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_array_expression(
        &mut self,
        span: Span,
        elements: SubRange<Option<Argument>>,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::ArrayExpression(
            self.array_expression(span, elements).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_object_expression(
        &mut self,
        span: Span,
        properties: SubRange<ObjectPropertyKind>,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::ObjectExpression(
            self.object_expression(span, properties).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_parenthesized_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::ParenthesizedExpression(
            self.parenthesized_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_import_expression(
        &mut self,
        span: Span,
        source: Expr,
        options: Option<Expr>,
        phase: Option<ImportPhase>,
        sync: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::ImportExpression(
            self.import_expression(span, source, options, phase, sync)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_await_expression(
        &mut self,
        span: Span,
        argument: Expr,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::AwaitExpression(
            self.await_expression(span, argument).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_yield_expression(
        &mut self,
        span: Span,
        argument: Option<Expr>,
        delegate: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::YieldExpression(
            self.yield_expression(span, argument, delegate).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_private_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::PrivateIdentifier(
            self.private_identifier(span, name).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::TsNonNullExpression(
            self.ts_non_null_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_ts_instantiation_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_arguments: TsTypeParameterInstantiation,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::TsInstantiationExpression(
            self.ts_instantiation_expression(span, expression, type_arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_jsx_element(
        &mut self,
        span: Span,
        opening_element: JsxOpeningElement,
        children: SubRange<JsxChild>,
        closing_element: Option<JsxClosingElement>,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::JsxElement(
            self.jsx_element(span, opening_element, children, closing_element)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_expr_jsx_fragment(
        &mut self,
        span: Span,
        opening_fragment: JsxOpeningFragment,
        children: SubRange<JsxChild>,
        closing_fragment: JsxClosingFragment,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Expr(Expr::JsxFragment(
            self.jsx_fragment(span, opening_fragment, children, closing_fragment)
                .into(),
        ))
    }
    #[inline]
    pub fn export_default_declaration_kind_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        )
    }
    #[inline]
    pub fn export_default_declaration_kind_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        )
    }
    #[inline]
    pub fn export_default_declaration_kind_ts_function(
        &mut self,
        span: Span,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        generator: bool,
        r#async: bool,
        declare: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::TsFunction(
            self.ts_function(
                span,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                generator,
                r#async,
                declare,
            )
            .into(),
        )
    }
    #[inline]
    pub fn export_default_declaration_kind_ts_interface_declaration(
        &mut self,
        span: Span,
        id: BindingIdentifier,
        type_parameters: Option<TsTypeParameterDeclaration>,
        extends: SubRange<TsInterfaceHeritage>,
        body: TsInterfaceBody,
        declare: bool,
    ) -> ExportDefaultDeclarationKind {
        ExportDefaultDeclarationKind::TsInterfaceDeclaration(
            self.ts_interface_declaration(span, id, type_parameters, extends, body, declare)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_any_keyword(&mut self, span: Span) -> TsType {
        TsType::TsAnyKeyword(self.ts_any_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_unknown_keyword(&mut self, span: Span) -> TsType {
        TsType::TsUnknownKeyword(self.ts_unknown_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_never_keyword(&mut self, span: Span) -> TsType {
        TsType::TsNeverKeyword(self.ts_never_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_void_keyword(&mut self, span: Span) -> TsType {
        TsType::TsVoidKeyword(self.ts_void_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_null_keyword(&mut self, span: Span) -> TsType {
        TsType::TsNullKeyword(self.ts_null_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_undefined_keyword(&mut self, span: Span) -> TsType {
        TsType::TsUndefinedKeyword(self.ts_undefined_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_string_keyword(&mut self, span: Span) -> TsType {
        TsType::TsStringKeyword(self.ts_string_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_number_keyword(&mut self, span: Span) -> TsType {
        TsType::TsNumberKeyword(self.ts_number_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_big_int_keyword(&mut self, span: Span) -> TsType {
        TsType::TsBigIntKeyword(self.ts_big_int_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_boolean_keyword(&mut self, span: Span) -> TsType {
        TsType::TsBooleanKeyword(self.ts_boolean_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_symbol_keyword(&mut self, span: Span) -> TsType {
        TsType::TsSymbolKeyword(self.ts_symbol_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_object_keyword(&mut self, span: Span) -> TsType {
        TsType::TsObjectKeyword(self.ts_object_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_intrinsic_keyword(&mut self, span: Span) -> TsType {
        TsType::TsIntrinsicKeyword(self.ts_intrinsic_keyword(span).into())
    }
    #[inline]
    pub fn ts_type_ts_this_type(&mut self, span: Span) -> TsType {
        TsType::TsThisType(self.ts_this_type(span).into())
    }
    #[inline]
    pub fn ts_type_ts_type_reference(
        &mut self,
        span: Span,
        type_name: TsTypeName,
        type_arguments: Option<TsTypeParameterInstantiation>,
    ) -> TsType {
        TsType::TsTypeReference(
            self.ts_type_reference(span, type_name, type_arguments)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_type_query(
        &mut self,
        span: Span,
        expr_name: TsTypeQueryExprName,
        type_arguments: Option<TsTypeParameterInstantiation>,
    ) -> TsType {
        TsType::TsTypeQuery(self.ts_type_query(span, expr_name, type_arguments).into())
    }
    #[inline]
    pub fn ts_type_ts_import_type(
        &mut self,
        span: Span,
        source: StringLiteral,
        options: Option<Expr>,
        qualifier: Option<TsImportTypeQualifier>,
        type_arguments: Option<TsTypeParameterInstantiation>,
    ) -> TsType {
        TsType::TsImportType(
            self.ts_import_type(span, source, options, qualifier, type_arguments)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_literal_type(&mut self, span: Span, literal: TsLiteral) -> TsType {
        TsType::TsLiteralType(self.ts_literal_type(span, literal).into())
    }
    #[inline]
    pub fn ts_type_ts_template_literal_type(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        types: SubRange<TsType>,
    ) -> TsType {
        TsType::TsTemplateLiteralType(self.ts_template_literal_type(span, quasis, types).into())
    }
    #[inline]
    pub fn ts_type_ts_array_type(&mut self, span: Span, element_type: TsType) -> TsType {
        TsType::TsArrayType(self.ts_array_type(span, element_type).into())
    }
    #[inline]
    pub fn ts_type_ts_indexed_access_type(
        &mut self,
        span: Span,
        object_type: TsType,
        index_type: TsType,
    ) -> TsType {
        TsType::TsIndexedAccessType(
            self.ts_indexed_access_type(span, object_type, index_type)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_tuple_type(
        &mut self,
        span: Span,
        element_types: SubRange<TsTupleElement>,
    ) -> TsType {
        TsType::TsTupleType(self.ts_tuple_type(span, element_types).into())
    }
    #[inline]
    pub fn ts_type_ts_optional_type(&mut self, span: Span, type_annotation: TsType) -> TsType {
        TsType::TsOptionalType(self.ts_optional_type(span, type_annotation).into())
    }
    #[inline]
    pub fn ts_type_ts_rest_type(&mut self, span: Span, type_annotation: TsTupleElement) -> TsType {
        TsType::TsRestType(self.ts_rest_type(span, type_annotation).into())
    }
    #[inline]
    pub fn ts_type_ts_js_doc_nullable_type(
        &mut self,
        span: Span,
        type_annotation: TsType,
        postfix: bool,
    ) -> TsType {
        TsType::TsJsDocNullableType(
            self.ts_js_doc_nullable_type(span, type_annotation, postfix)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_js_doc_non_nullable_type(
        &mut self,
        span: Span,
        type_annotation: TsType,
        postfix: bool,
    ) -> TsType {
        TsType::TsJsDocNonNullableType(
            self.ts_js_doc_non_nullable_type(span, type_annotation, postfix)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_js_doc_unknown_type(&mut self, span: Span) -> TsType {
        TsType::TsJsDocUnknownType(self.ts_js_doc_unknown_type(span).into())
    }
    #[inline]
    pub fn ts_type_ts_union_type(&mut self, span: Span, types: SubRange<TsType>) -> TsType {
        TsType::TsUnionType(self.ts_union_type(span, types).into())
    }
    #[inline]
    pub fn ts_type_ts_intersection_type(&mut self, span: Span, types: SubRange<TsType>) -> TsType {
        TsType::TsIntersectionType(self.ts_intersection_type(span, types).into())
    }
    #[inline]
    pub fn ts_type_ts_conditional_type(
        &mut self,
        span: Span,
        check_type: TsType,
        extends_type: TsType,
        true_type: TsType,
        false_type: TsType,
    ) -> TsType {
        TsType::TsConditionalType(
            self.ts_conditional_type(span, check_type, extends_type, true_type, false_type)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_infer_type(&mut self, span: Span, type_parameter: TsTypeParameter) -> TsType {
        TsType::TsInferType(self.ts_infer_type(span, type_parameter).into())
    }
    #[inline]
    pub fn ts_type_ts_type_operator(
        &mut self,
        span: Span,
        operator: TsTypeOperatorKind,
        type_annotation: TsType,
    ) -> TsType {
        TsType::TsTypeOperator(
            self.ts_type_operator(span, operator, type_annotation)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_parenthesized_type(&mut self, span: Span, type_annotation: TsType) -> TsType {
        TsType::TsParenthesizedType(self.ts_parenthesized_type(span, type_annotation).into())
    }
    #[inline]
    pub fn ts_type_ts_function_type(
        &mut self,
        span: Span,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: TsTypeAnnotation,
    ) -> TsType {
        TsType::TsFunctionType(
            self.ts_function_type(span, type_parameters, this_param, params, return_type)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_constructor_type(
        &mut self,
        span: Span,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: TsTypeAnnotation,
        r#abstract: bool,
    ) -> TsType {
        TsType::TsConstructorType(
            self.ts_constructor_type(span, type_parameters, params, return_type, r#abstract)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_type_predicate(
        &mut self,
        span: Span,
        parameter_name: TsTypePredicateName,
        type_annotation: Option<TsTypeAnnotation>,
        asserts: bool,
    ) -> TsType {
        TsType::TsTypePredicate(
            self.ts_type_predicate(span, parameter_name, type_annotation, asserts)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_ts_type_literal(
        &mut self,
        span: Span,
        members: SubRange<TsTypeElement>,
    ) -> TsType {
        TsType::TsTypeLiteral(self.ts_type_literal(span, members).into())
    }
    #[inline]
    pub fn ts_type_ts_mapped_type(
        &mut self,
        span: Span,
        key: BindingIdentifier,
        constraint: TsType,
        name_type: Option<TsType>,
        type_annotation: Option<TsType>,
        optional: TsMappedTypeModifier,
        readonly: TsMappedTypeModifier,
    ) -> TsType {
        TsType::TsMappedType(
            self.ts_mapped_type(
                span,
                key,
                constraint,
                name_type,
                type_annotation,
                optional,
                readonly,
            )
            .into(),
        )
    }
    #[inline]
    pub fn ts_type_name_identifier_reference(&mut self, span: Span, name: AstUtf8) -> TsTypeName {
        TsTypeName::IdentifierReference(self.identifier_reference(span, name).into())
    }
    #[inline]
    pub fn ts_type_name_ts_qualified_name(
        &mut self,
        span: Span,
        left: TsQualifiedNameLeft,
        right: IdentifierName,
    ) -> TsTypeName {
        TsTypeName::TsQualifiedName(self.ts_qualified_name(span, left, right).into())
    }
    #[inline]
    pub fn ts_qualified_name_left_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> TsQualifiedNameLeft {
        TsQualifiedNameLeft::IdentifierReference(self.identifier_reference(span, name).into())
    }
    #[inline]
    pub fn ts_qualified_name_left_identifier_name(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> TsQualifiedNameLeft {
        TsQualifiedNameLeft::IdentifierName(self.identifier_name(span, name).into())
    }
    #[inline]
    pub fn ts_qualified_name_left_binding_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> TsQualifiedNameLeft {
        TsQualifiedNameLeft::BindingIdentifier(self.binding_identifier(span, name).into())
    }
    #[inline]
    pub fn ts_qualified_name_left_this_expression(&mut self, span: Span) -> TsQualifiedNameLeft {
        TsQualifiedNameLeft::ThisExpression(self.this_expression(span).into())
    }
    #[inline]
    pub fn ts_qualified_name_left_ts_qualified_name(
        &mut self,
        span: Span,
        left: TsQualifiedNameLeft,
        right: IdentifierName,
    ) -> TsQualifiedNameLeft {
        TsQualifiedNameLeft::TsQualifiedName(self.ts_qualified_name(span, left, right).into())
    }
    #[inline]
    pub fn ts_import_type_qualifier_identifier_name(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> TsImportTypeQualifier {
        TsImportTypeQualifier::IdentifierName(self.identifier_name(span, name).into())
    }
    #[inline]
    pub fn ts_import_type_qualifier_ts_qualified_name(
        &mut self,
        span: Span,
        left: TsQualifiedNameLeft,
        right: IdentifierName,
    ) -> TsImportTypeQualifier {
        TsImportTypeQualifier::TsQualifiedName(self.ts_qualified_name(span, left, right).into())
    }
    #[inline]
    pub fn ts_type_query_expr_name_ts_type_name_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> TsTypeQueryExprName {
        TsTypeQueryExprName::TsTypeName(TsTypeName::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn ts_type_query_expr_name_ts_type_name_ts_qualified_name(
        &mut self,
        span: Span,
        left: TsQualifiedNameLeft,
        right: IdentifierName,
    ) -> TsTypeQueryExprName {
        TsTypeQueryExprName::TsTypeName(TsTypeName::TsQualifiedName(
            self.ts_qualified_name(span, left, right).into(),
        ))
    }
    #[inline]
    pub fn ts_type_query_expr_name_this_expression(&mut self, span: Span) -> TsTypeQueryExprName {
        TsTypeQueryExprName::ThisExpression(self.this_expression(span).into())
    }
    #[inline]
    pub fn ts_type_query_expr_name_ts_import_type(
        &mut self,
        span: Span,
        source: StringLiteral,
        options: Option<Expr>,
        qualifier: Option<TsImportTypeQualifier>,
        type_arguments: Option<TsTypeParameterInstantiation>,
    ) -> TsTypeQueryExprName {
        TsTypeQueryExprName::TsImportType(
            self.ts_import_type(span, source, options, qualifier, type_arguments)
                .into(),
        )
    }
    #[inline]
    pub fn ts_literal_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> TsLiteral {
        TsLiteral::StringLiteral(self.string_literal(span, value, raw).into())
    }
    #[inline]
    pub fn ts_literal_numeric_literal(
        &mut self,
        span: Span,
        value: f64,
        raw: Option<AstUtf8>,
    ) -> TsLiteral {
        TsLiteral::NumericLiteral(self.numeric_literal(span, value, raw).into())
    }
    #[inline]
    pub fn ts_literal_big_int_literal(&mut self, span: Span, raw: AstUtf8) -> TsLiteral {
        TsLiteral::BigIntLiteral(self.big_int_literal(span, raw).into())
    }
    #[inline]
    pub fn ts_literal_boolean_literal(&mut self, span: Span, value: bool) -> TsLiteral {
        TsLiteral::BooleanLiteral(self.boolean_literal(span, value).into())
    }
    #[inline]
    pub fn ts_literal_template_literal(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        expressions: SubRange<Expr>,
    ) -> TsLiteral {
        TsLiteral::TemplateLiteral(self.template_literal(span, quasis, expressions).into())
    }
    #[inline]
    pub fn ts_literal_unary_expression(
        &mut self,
        span: Span,
        argument: Expr,
        operator: UnaryOperator,
    ) -> TsLiteral {
        TsLiteral::UnaryExpression(self.unary_expression(span, argument, operator).into())
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_any_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsAnyKeyword(self.ts_any_keyword(span).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_unknown_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsUnknownKeyword(
            self.ts_unknown_keyword(span).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_never_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsNeverKeyword(self.ts_never_keyword(span).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_void_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsVoidKeyword(self.ts_void_keyword(span).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_null_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsNullKeyword(self.ts_null_keyword(span).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_undefined_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsUndefinedKeyword(
            self.ts_undefined_keyword(span).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_string_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsStringKeyword(self.ts_string_keyword(span).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_number_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsNumberKeyword(self.ts_number_keyword(span).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_big_int_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsBigIntKeyword(
            self.ts_big_int_keyword(span).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_boolean_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsBooleanKeyword(
            self.ts_boolean_keyword(span).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_symbol_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsSymbolKeyword(self.ts_symbol_keyword(span).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_object_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsObjectKeyword(self.ts_object_keyword(span).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_intrinsic_keyword(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsIntrinsicKeyword(
            self.ts_intrinsic_keyword(span).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_this_type(&mut self, span: Span) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsThisType(self.ts_this_type(span).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_type_reference(
        &mut self,
        span: Span,
        type_name: TsTypeName,
        type_arguments: Option<TsTypeParameterInstantiation>,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsTypeReference(
            self.ts_type_reference(span, type_name, type_arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_type_query(
        &mut self,
        span: Span,
        expr_name: TsTypeQueryExprName,
        type_arguments: Option<TsTypeParameterInstantiation>,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsTypeQuery(
            self.ts_type_query(span, expr_name, type_arguments).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_import_type(
        &mut self,
        span: Span,
        source: StringLiteral,
        options: Option<Expr>,
        qualifier: Option<TsImportTypeQualifier>,
        type_arguments: Option<TsTypeParameterInstantiation>,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsImportType(
            self.ts_import_type(span, source, options, qualifier, type_arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_literal_type(
        &mut self,
        span: Span,
        literal: TsLiteral,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsLiteralType(
            self.ts_literal_type(span, literal).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_template_literal_type(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        types: SubRange<TsType>,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsTemplateLiteralType(
            self.ts_template_literal_type(span, quasis, types).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_array_type(
        &mut self,
        span: Span,
        element_type: TsType,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsArrayType(
            self.ts_array_type(span, element_type).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_indexed_access_type(
        &mut self,
        span: Span,
        object_type: TsType,
        index_type: TsType,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsIndexedAccessType(
            self.ts_indexed_access_type(span, object_type, index_type)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_tuple_type(
        &mut self,
        span: Span,
        element_types: SubRange<TsTupleElement>,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsTupleType(
            self.ts_tuple_type(span, element_types).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_optional_type(
        &mut self,
        span: Span,
        type_annotation: TsType,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsOptionalType(
            self.ts_optional_type(span, type_annotation).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_rest_type(
        &mut self,
        span: Span,
        type_annotation: TsTupleElement,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsRestType(
            self.ts_rest_type(span, type_annotation).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_js_doc_nullable_type(
        &mut self,
        span: Span,
        type_annotation: TsType,
        postfix: bool,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsJsDocNullableType(
            self.ts_js_doc_nullable_type(span, type_annotation, postfix)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_js_doc_non_nullable_type(
        &mut self,
        span: Span,
        type_annotation: TsType,
        postfix: bool,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsJsDocNonNullableType(
            self.ts_js_doc_non_nullable_type(span, type_annotation, postfix)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_js_doc_unknown_type(
        &mut self,
        span: Span,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsJsDocUnknownType(
            self.ts_js_doc_unknown_type(span).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_union_type(
        &mut self,
        span: Span,
        types: SubRange<TsType>,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsUnionType(self.ts_union_type(span, types).into()))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_intersection_type(
        &mut self,
        span: Span,
        types: SubRange<TsType>,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsIntersectionType(
            self.ts_intersection_type(span, types).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_conditional_type(
        &mut self,
        span: Span,
        check_type: TsType,
        extends_type: TsType,
        true_type: TsType,
        false_type: TsType,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsConditionalType(
            self.ts_conditional_type(span, check_type, extends_type, true_type, false_type)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_infer_type(
        &mut self,
        span: Span,
        type_parameter: TsTypeParameter,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsInferType(
            self.ts_infer_type(span, type_parameter).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_type_operator(
        &mut self,
        span: Span,
        operator: TsTypeOperatorKind,
        type_annotation: TsType,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsTypeOperator(
            self.ts_type_operator(span, operator, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_parenthesized_type(
        &mut self,
        span: Span,
        type_annotation: TsType,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsParenthesizedType(
            self.ts_parenthesized_type(span, type_annotation).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_function_type(
        &mut self,
        span: Span,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: TsTypeAnnotation,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsFunctionType(
            self.ts_function_type(span, type_parameters, this_param, params, return_type)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_constructor_type(
        &mut self,
        span: Span,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: TsTypeAnnotation,
        r#abstract: bool,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsConstructorType(
            self.ts_constructor_type(span, type_parameters, params, return_type, r#abstract)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_type_predicate(
        &mut self,
        span: Span,
        parameter_name: TsTypePredicateName,
        type_annotation: Option<TsTypeAnnotation>,
        asserts: bool,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsTypePredicate(
            self.ts_type_predicate(span, parameter_name, type_annotation, asserts)
                .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_type_literal(
        &mut self,
        span: Span,
        members: SubRange<TsTypeElement>,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsTypeLiteral(
            self.ts_type_literal(span, members).into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_type_ts_mapped_type(
        &mut self,
        span: Span,
        key: BindingIdentifier,
        constraint: TsType,
        name_type: Option<TsType>,
        type_annotation: Option<TsType>,
        optional: TsMappedTypeModifier,
        readonly: TsMappedTypeModifier,
    ) -> TsTupleElement {
        TsTupleElement::TsType(TsType::TsMappedType(
            self.ts_mapped_type(
                span,
                key,
                constraint,
                name_type,
                type_annotation,
                optional,
                readonly,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn ts_tuple_element_ts_named_tuple_member(
        &mut self,
        span: Span,
        label: IdentifierName,
        element_type: TsType,
        optional: bool,
    ) -> TsTupleElement {
        TsTupleElement::TsNamedTupleMember(
            self.ts_named_tuple_member(span, label, element_type, optional)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_element_ts_property_signature(
        &mut self,
        span: Span,
        key: PropertyKey,
        type_annotation: Option<TsTypeAnnotation>,
        computed: bool,
        optional: bool,
        readonly: bool,
    ) -> TsTypeElement {
        TsTypeElement::TsPropertySignature(
            self.ts_property_signature(span, key, type_annotation, computed, optional, readonly)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_element_ts_method_signature(
        &mut self,
        span: Span,
        key: PropertyKey,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        kind: TsMethodSignatureKind,
        computed: bool,
        optional: bool,
    ) -> TsTypeElement {
        TsTypeElement::TsMethodSignature(
            self.ts_method_signature(
                span,
                key,
                type_parameters,
                this_param,
                params,
                return_type,
                kind,
                computed,
                optional,
            )
            .into(),
        )
    }
    #[inline]
    pub fn ts_type_element_ts_call_signature_declaration(
        &mut self,
        span: Span,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
    ) -> TsTypeElement {
        TsTypeElement::TsCallSignatureDeclaration(
            self.ts_call_signature_declaration(
                span,
                type_parameters,
                this_param,
                params,
                return_type,
            )
            .into(),
        )
    }
    #[inline]
    pub fn ts_type_element_ts_construct_signature_declaration(
        &mut self,
        span: Span,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
    ) -> TsTypeElement {
        TsTypeElement::TsConstructSignatureDeclaration(
            self.ts_construct_signature_declaration(span, type_parameters, params, return_type)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_element_ts_index_signature(
        &mut self,
        span: Span,
        parameters: SubRange<TsIndexSignatureParameter>,
        type_annotation: TsTypeAnnotation,
        readonly: bool,
        r#static: bool,
    ) -> TsTypeElement {
        TsTypeElement::TsIndexSignature(
            self.ts_index_signature(span, parameters, type_annotation, readonly, r#static)
                .into(),
        )
    }
    #[inline]
    pub fn ts_type_predicate_name_identifier_name(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> TsTypePredicateName {
        TsTypePredicateName::IdentifierName(self.identifier_name(span, name).into())
    }
    #[inline]
    pub fn ts_type_predicate_name_ts_this_type(&mut self, span: Span) -> TsTypePredicateName {
        TsTypePredicateName::TsThisType(self.ts_this_type(span).into())
    }
    #[inline]
    pub fn ts_enum_member_name_identifier_name(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> TsEnumMemberName {
        TsEnumMemberName::IdentifierName(self.identifier_name(span, name).into())
    }
    #[inline]
    pub fn ts_enum_member_name_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> TsEnumMemberName {
        TsEnumMemberName::StringLiteral(self.string_literal(span, value, raw).into())
    }
    #[inline]
    pub fn ts_enum_member_name_template_literal(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        expressions: SubRange<Expr>,
    ) -> TsEnumMemberName {
        TsEnumMemberName::TemplateLiteral(self.template_literal(span, quasis, expressions).into())
    }
    #[inline]
    pub fn ts_module_name_binding_identifier(&mut self, span: Span, name: AstUtf8) -> TsModuleName {
        TsModuleName::BindingIdentifier(self.binding_identifier(span, name).into())
    }
    #[inline]
    pub fn ts_module_name_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> TsModuleName {
        TsModuleName::StringLiteral(self.string_literal(span, value, raw).into())
    }
    #[inline]
    pub fn ts_module_name_ts_qualified_name(
        &mut self,
        span: Span,
        left: TsQualifiedNameLeft,
        right: IdentifierName,
    ) -> TsModuleName {
        TsModuleName::TsQualifiedName(self.ts_qualified_name(span, left, right).into())
    }
    #[inline]
    pub fn ts_module_body_ts_module_block(
        &mut self,
        span: Span,
        directives: SubRange<Directive>,
        body: SubRange<Stmt>,
    ) -> TsModuleBody {
        TsModuleBody::TsModuleBlock(self.ts_module_block(span, directives, body).into())
    }
    #[inline]
    pub fn ts_module_body_ts_module_declaration(
        &mut self,
        span: Span,
        id: TsModuleName,
        attributes: Option<TsTypeLiteral>,
        body: Option<TsModuleBody>,
        kind: TsModuleDeclarationKind,
        declare: bool,
    ) -> TsModuleBody {
        TsModuleBody::TsModuleDeclaration(
            self.ts_module_declaration(span, id, attributes, body, kind, declare)
                .into(),
        )
    }
    #[inline]
    pub fn ts_module_reference_ts_type_name_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> TsModuleReference {
        TsModuleReference::TsTypeName(TsTypeName::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn ts_module_reference_ts_type_name_ts_qualified_name(
        &mut self,
        span: Span,
        left: TsQualifiedNameLeft,
        right: IdentifierName,
    ) -> TsModuleReference {
        TsModuleReference::TsTypeName(TsTypeName::TsQualifiedName(
            self.ts_qualified_name(span, left, right).into(),
        ))
    }
    #[inline]
    pub fn ts_module_reference_ts_external_module_reference(
        &mut self,
        span: Span,
        expression: StringLiteral,
    ) -> TsModuleReference {
        TsModuleReference::TsExternalModuleReference(
            self.ts_external_module_reference(span, expression).into(),
        )
    }
    #[inline]
    pub fn jsx_element_name_jsx_identifier(&mut self, span: Span, name: AstUtf8) -> JsxElementName {
        JsxElementName::JsxIdentifier(self.jsx_identifier(span, name).into())
    }
    #[inline]
    pub fn jsx_element_name_jsx_namespaced_name(
        &mut self,
        span: Span,
        namespace: JsxIdentifier,
        name: JsxIdentifier,
    ) -> JsxElementName {
        JsxElementName::JsxNamespacedName(self.jsx_namespaced_name(span, namespace, name).into())
    }
    #[inline]
    pub fn jsx_element_name_jsx_member_expression(
        &mut self,
        span: Span,
        object: JsxMemberExpressionObject,
        property: JsxIdentifier,
    ) -> JsxElementName {
        JsxElementName::JsxMemberExpression(
            self.jsx_member_expression(span, object, property).into(),
        )
    }
    #[inline]
    pub fn jsx_member_expression_object_jsx_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> JsxMemberExpressionObject {
        JsxMemberExpressionObject::JsxIdentifier(self.jsx_identifier(span, name).into())
    }
    #[inline]
    pub fn jsx_member_expression_object_jsx_member_expression(
        &mut self,
        span: Span,
        object: JsxMemberExpressionObject,
        property: JsxIdentifier,
    ) -> JsxMemberExpressionObject {
        JsxMemberExpressionObject::JsxMemberExpression(
            self.jsx_member_expression(span, object, property).into(),
        )
    }
    #[inline]
    pub fn jsx_attribute_name_jsx_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> JsxAttributeName {
        JsxAttributeName::JsxIdentifier(self.jsx_identifier(span, name).into())
    }
    #[inline]
    pub fn jsx_attribute_name_jsx_namespaced_name(
        &mut self,
        span: Span,
        namespace: JsxIdentifier,
        name: JsxIdentifier,
    ) -> JsxAttributeName {
        JsxAttributeName::JsxNamespacedName(self.jsx_namespaced_name(span, namespace, name).into())
    }
    #[inline]
    pub fn jsx_attribute_item_jsx_attribute(
        &mut self,
        span: Span,
        name: JsxAttributeName,
        value: Option<JsxAttributeValue>,
    ) -> JsxAttributeItem {
        JsxAttributeItem::JsxAttribute(self.jsx_attribute(span, name, value).into())
    }
    #[inline]
    pub fn jsx_attribute_item_jsx_spread_attribute(
        &mut self,
        span: Span,
        argument: Expr,
    ) -> JsxAttributeItem {
        JsxAttributeItem::JsxSpreadAttribute(self.jsx_spread_attribute(span, argument).into())
    }
    #[inline]
    pub fn jsx_attribute_value_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> JsxAttributeValue {
        JsxAttributeValue::StringLiteral(self.string_literal(span, value, raw).into())
    }
    #[inline]
    pub fn jsx_attribute_value_jsx_expression_container(
        &mut self,
        span: Span,
        expression: JsxExpression,
    ) -> JsxAttributeValue {
        JsxAttributeValue::JsxExpressionContainer(
            self.jsx_expression_container(span, expression).into(),
        )
    }
    #[inline]
    pub fn jsx_attribute_value_jsx_element(
        &mut self,
        span: Span,
        opening_element: JsxOpeningElement,
        children: SubRange<JsxChild>,
        closing_element: Option<JsxClosingElement>,
    ) -> JsxAttributeValue {
        JsxAttributeValue::JsxElement(
            self.jsx_element(span, opening_element, children, closing_element)
                .into(),
        )
    }
    #[inline]
    pub fn jsx_attribute_value_jsx_fragment(
        &mut self,
        span: Span,
        opening_fragment: JsxOpeningFragment,
        children: SubRange<JsxChild>,
        closing_fragment: JsxClosingFragment,
    ) -> JsxAttributeValue {
        JsxAttributeValue::JsxFragment(
            self.jsx_fragment(span, opening_fragment, children, closing_fragment)
                .into(),
        )
    }
    #[inline]
    pub fn jsx_expression_expr_identifier_reference(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::IdentifierReference(
            self.identifier_reference(span, name).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_this_expression(&mut self, span: Span) -> JsxExpression {
        JsxExpression::Expr(Expr::ThisExpression(self.this_expression(span).into()))
    }
    #[inline]
    pub fn jsx_expression_expr_super(&mut self, span: Span) -> JsxExpression {
        JsxExpression::Expr(Expr::Super(self.super_(span).into()))
    }
    #[inline]
    pub fn jsx_expression_expr_meta_property(
        &mut self,
        span: Span,
        meta: IdentifierName,
        property: IdentifierName,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::MetaProperty(
            self.meta_property(span, meta, property).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_string_literal(
        &mut self,
        span: Span,
        value: AstWtf8,
        raw: AstUtf8,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::StringLiteral(
            self.string_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_numeric_literal(
        &mut self,
        span: Span,
        value: f64,
        raw: Option<AstUtf8>,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::NumericLiteral(
            self.numeric_literal(span, value, raw).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_big_int_literal(
        &mut self,
        span: Span,
        raw: AstUtf8,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::BigIntLiteral(self.big_int_literal(span, raw).into()))
    }
    #[inline]
    pub fn jsx_expression_expr_boolean_literal(
        &mut self,
        span: Span,
        value: bool,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::BooleanLiteral(
            self.boolean_literal(span, value).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_null_literal(&mut self, span: Span) -> JsxExpression {
        JsxExpression::Expr(Expr::NullLiteral(self.null_literal(span).into()))
    }
    #[inline]
    pub fn jsx_expression_expr_reg_exp_literal(
        &mut self,
        span: Span,
        pattern: AstUtf8,
        flags: AstUtf8,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::RegExpLiteral(
            self.reg_exp_literal(span, pattern, flags).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_template_literal(
        &mut self,
        span: Span,
        quasis: SubRange<TemplateElement>,
        expressions: SubRange<Expr>,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::TemplateLiteral(
            self.template_literal(span, quasis, expressions).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_binary_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: BinaryOperator,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::BinaryExpression(
            self.binary_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_logical_expression(
        &mut self,
        span: Span,
        left: Expr,
        right: Expr,
        operator: LogicalOperator,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::LogicalExpression(
            self.logical_expression(span, left, right, operator).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_unary_expression(
        &mut self,
        span: Span,
        argument: Expr,
        operator: UnaryOperator,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::UnaryExpression(
            self.unary_expression(span, argument, operator).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_update_expression(
        &mut self,
        span: Span,
        argument: SimpleAssignmentTarget,
        operator: UpdateOperator,
        prefix: bool,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::UpdateExpression(
            self.update_expression(span, argument, operator, prefix)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_assignment_expression(
        &mut self,
        span: Span,
        left: AssignmentTarget,
        right: Expr,
        operator: AssignmentOperator,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::AssignmentExpression(
            self.assignment_expression(span, left, right, operator)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_conditional_expression(
        &mut self,
        span: Span,
        test: Expr,
        consequent: Expr,
        alternate: Expr,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::ConditionalExpression(
            self.conditional_expression(span, test, consequent, alternate)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_sequence_expression(
        &mut self,
        span: Span,
        expressions: SubRange<Expr>,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::SequenceExpression(
            self.sequence_expression(span, expressions).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_member_expression(
        &mut self,
        span: Span,
        object: Expr,
        property: PropertyKey,
        computed: bool,
        optional: bool,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::MemberExpression(
            self.member_expression(span, object, property, computed, optional)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_call_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
        optional: bool,
        pure: bool,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::CallExpression(
            self.call_expression(span, callee, type_arguments, arguments, optional, pure)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_chain_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::ChainExpression(
            self.chain_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_new_expression(
        &mut self,
        span: Span,
        callee: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        arguments: SubRange<Argument>,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::NewExpression(
            self.new_expression(span, callee, type_arguments, arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_tagged_template_expression(
        &mut self,
        span: Span,
        tag: Expr,
        type_arguments: Option<TsTypeParameterInstantiation>,
        quasi: TemplateLiteral,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::TaggedTemplateExpression(
            self.tagged_template_expression(span, tag, type_arguments, quasi)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_arrow_function_expression(
        &mut self,
        span: Span,
        expression: bool,
        r#async: bool,
        type_parameters: Option<TsTypeParameterDeclaration>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: ArrowFunctionBody,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::ArrowFunctionExpression(
            self.arrow_function_expression(
                span,
                expression,
                r#async,
                type_parameters,
                params,
                return_type,
                body,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_array_expression(
        &mut self,
        span: Span,
        elements: SubRange<Option<Argument>>,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::ArrayExpression(
            self.array_expression(span, elements).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_object_expression(
        &mut self,
        span: Span,
        properties: SubRange<ObjectPropertyKind>,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::ObjectExpression(
            self.object_expression(span, properties).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_parenthesized_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::ParenthesizedExpression(
            self.parenthesized_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_function(
        &mut self,
        span: Span,
        function_type: FunctionType,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        this_param: Option<TsThisParameter>,
        params: FormalParameters,
        return_type: Option<TsTypeAnnotation>,
        body: FunctionBody,
        generator: bool,
        r#async: bool,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::Function(
            self.function(
                span,
                function_type,
                id,
                type_parameters,
                this_param,
                params,
                return_type,
                body,
                generator,
                r#async,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_class(
        &mut self,
        span: Span,
        class_type: ClassType,
        decorators: SubRange<Decorator>,
        id: Option<BindingIdentifier>,
        type_parameters: Option<TsTypeParameterDeclaration>,
        super_class: Option<Expr>,
        super_type_arguments: Option<TsTypeParameterInstantiation>,
        implements: SubRange<TsClassImplements>,
        body: ClassBody,
        r#abstract: bool,
        declare: bool,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::Class(
            self.class(
                span,
                class_type,
                decorators,
                id,
                type_parameters,
                super_class,
                super_type_arguments,
                implements,
                body,
                r#abstract,
                declare,
            )
            .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_import_expression(
        &mut self,
        span: Span,
        source: Expr,
        options: Option<Expr>,
        phase: Option<ImportPhase>,
        sync: bool,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::ImportExpression(
            self.import_expression(span, source, options, phase, sync)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_await_expression(
        &mut self,
        span: Span,
        argument: Expr,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::AwaitExpression(
            self.await_expression(span, argument).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_yield_expression(
        &mut self,
        span: Span,
        argument: Option<Expr>,
        delegate: bool,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::YieldExpression(
            self.yield_expression(span, argument, delegate).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_private_identifier(
        &mut self,
        span: Span,
        name: AstUtf8,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::PrivateIdentifier(
            self.private_identifier(span, name).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_ts_as_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::TsAsExpression(
            self.ts_as_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_ts_satisfies_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_annotation: TsType,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::TsSatisfiesExpression(
            self.ts_satisfies_expression(span, expression, type_annotation)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_ts_type_assertion(
        &mut self,
        span: Span,
        type_annotation: TsType,
        expression: Expr,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::TsTypeAssertion(
            self.ts_type_assertion(span, type_annotation, expression)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_ts_non_null_expression(
        &mut self,
        span: Span,
        expression: Expr,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::TsNonNullExpression(
            self.ts_non_null_expression(span, expression).into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_ts_instantiation_expression(
        &mut self,
        span: Span,
        expression: Expr,
        type_arguments: TsTypeParameterInstantiation,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::TsInstantiationExpression(
            self.ts_instantiation_expression(span, expression, type_arguments)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_jsx_element(
        &mut self,
        span: Span,
        opening_element: JsxOpeningElement,
        children: SubRange<JsxChild>,
        closing_element: Option<JsxClosingElement>,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::JsxElement(
            self.jsx_element(span, opening_element, children, closing_element)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_expr_jsx_fragment(
        &mut self,
        span: Span,
        opening_fragment: JsxOpeningFragment,
        children: SubRange<JsxChild>,
        closing_fragment: JsxClosingFragment,
    ) -> JsxExpression {
        JsxExpression::Expr(Expr::JsxFragment(
            self.jsx_fragment(span, opening_fragment, children, closing_fragment)
                .into(),
        ))
    }
    #[inline]
    pub fn jsx_expression_jsx_empty_expression(&mut self, span: Span) -> JsxExpression {
        JsxExpression::JsxEmptyExpression(self.jsx_empty_expression(span).into())
    }
    #[inline]
    pub fn jsx_child_jsx_text(&mut self, span: Span, value: AstUtf8) -> JsxChild {
        JsxChild::JsxText(self.jsx_text(span, value).into())
    }
    #[inline]
    pub fn jsx_child_jsx_expression_container(
        &mut self,
        span: Span,
        expression: JsxExpression,
    ) -> JsxChild {
        JsxChild::JsxExpressionContainer(self.jsx_expression_container(span, expression).into())
    }
    #[inline]
    pub fn jsx_child_jsx_spread_child(&mut self, span: Span, expression: Expr) -> JsxChild {
        JsxChild::JsxSpreadChild(self.jsx_spread_child(span, expression).into())
    }
    #[inline]
    pub fn jsx_child_jsx_element(
        &mut self,
        span: Span,
        opening_element: JsxOpeningElement,
        children: SubRange<JsxChild>,
        closing_element: Option<JsxClosingElement>,
    ) -> JsxChild {
        JsxChild::JsxElement(
            self.jsx_element(span, opening_element, children, closing_element)
                .into(),
        )
    }
    #[inline]
    pub fn jsx_child_jsx_fragment(
        &mut self,
        span: Span,
        opening_fragment: JsxOpeningFragment,
        children: SubRange<JsxChild>,
        closing_fragment: JsxClosingFragment,
    ) -> JsxChild {
        JsxChild::JsxFragment(
            self.jsx_fragment(span, opening_fragment, children, closing_fragment)
                .into(),
        )
    }
}
impl Stmt {
    #[inline]
    pub fn is_block_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BlockStatement
    }
    #[inline]
    pub fn is_break_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BreakStatement
    }
    #[inline]
    pub fn is_continue_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ContinueStatement
    }
    #[inline]
    pub fn is_debugger_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::DebuggerStatement
    }
    #[inline]
    pub fn is_do_while_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::DoWhileStatement
    }
    #[inline]
    pub fn is_empty_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::EmptyStatement
    }
    #[inline]
    pub fn is_expression_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ExpressionStatement
    }
    #[inline]
    pub fn is_for_in_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ForInStatement
    }
    #[inline]
    pub fn is_for_of_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ForOfStatement
    }
    #[inline]
    pub fn is_for_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ForStatement
    }
    #[inline]
    pub fn is_if_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IfStatement
    }
    #[inline]
    pub fn is_labeled_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::LabeledStatement
    }
    #[inline]
    pub fn is_return_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ReturnStatement
    }
    #[inline]
    pub fn is_switch_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::SwitchStatement
    }
    #[inline]
    pub fn is_throw_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ThrowStatement
    }
    #[inline]
    pub fn is_try_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TryStatement
    }
    #[inline]
    pub fn is_while_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::WhileStatement
    }
    #[inline]
    pub fn is_with_statement(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::WithStatement
    }
    #[inline]
    pub fn is_declaration(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::VariableDeclaration
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::TsFunction
                | NodeKind::TsTypeAliasDeclaration
                | NodeKind::TsInterfaceDeclaration
                | NodeKind::TsEnumDeclaration
                | NodeKind::TsModuleDeclaration
                | NodeKind::TsGlobalDeclaration
                | NodeKind::TsImportEqualsDeclaration
        )
    }
    #[inline]
    pub fn is_import_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ImportDeclaration
    }
    #[inline]
    pub fn is_export_named_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ExportNamedDeclaration
    }
    #[inline]
    pub fn is_export_default_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ExportDefaultDeclaration
    }
    #[inline]
    pub fn is_export_all_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ExportAllDeclaration
    }
    #[inline]
    pub fn is_ts_export_assignment(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsExportAssignment
    }
    #[inline]
    pub fn is_ts_namespace_export_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsNamespaceExportDeclaration
    }
    #[inline]
    pub fn as_block_statement(self, ast: &Ast<'_>) -> Option<BlockStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BlockStatement) {
            Some(BlockStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_break_statement(self, ast: &Ast<'_>) -> Option<BreakStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BreakStatement) {
            Some(BreakStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_continue_statement(self, ast: &Ast<'_>) -> Option<ContinueStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ContinueStatement) {
            Some(ContinueStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_debugger_statement(self, ast: &Ast<'_>) -> Option<DebuggerStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::DebuggerStatement) {
            Some(DebuggerStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_do_while_statement(self, ast: &Ast<'_>) -> Option<DoWhileStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::DoWhileStatement) {
            Some(DoWhileStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_empty_statement(self, ast: &Ast<'_>) -> Option<EmptyStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::EmptyStatement) {
            Some(EmptyStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_expression_statement(self, ast: &Ast<'_>) -> Option<ExpressionStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ExpressionStatement) {
            Some(ExpressionStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_for_in_statement(self, ast: &Ast<'_>) -> Option<ForInStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ForInStatement) {
            Some(ForInStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_for_of_statement(self, ast: &Ast<'_>) -> Option<ForOfStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ForOfStatement) {
            Some(ForOfStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_for_statement(self, ast: &Ast<'_>) -> Option<ForStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ForStatement) {
            Some(ForStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_if_statement(self, ast: &Ast<'_>) -> Option<IfStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IfStatement) {
            Some(IfStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_labeled_statement(self, ast: &Ast<'_>) -> Option<LabeledStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::LabeledStatement) {
            Some(LabeledStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_return_statement(self, ast: &Ast<'_>) -> Option<ReturnStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ReturnStatement) {
            Some(ReturnStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_switch_statement(self, ast: &Ast<'_>) -> Option<SwitchStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::SwitchStatement) {
            Some(SwitchStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_throw_statement(self, ast: &Ast<'_>) -> Option<ThrowStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ThrowStatement) {
            Some(ThrowStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_try_statement(self, ast: &Ast<'_>) -> Option<TryStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TryStatement) {
            Some(TryStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_while_statement(self, ast: &Ast<'_>) -> Option<WhileStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::WhileStatement) {
            Some(WhileStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_with_statement(self, ast: &Ast<'_>) -> Option<WithStatement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::WithStatement) {
            Some(WithStatement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_declaration(self, ast: &Ast<'_>) -> Option<Decl> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::VariableDeclaration
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::TsFunction
                | NodeKind::TsTypeAliasDeclaration
                | NodeKind::TsInterfaceDeclaration
                | NodeKind::TsEnumDeclaration
                | NodeKind::TsModuleDeclaration
                | NodeKind::TsGlobalDeclaration
                | NodeKind::TsImportEqualsDeclaration
        ) {
            Some(Decl(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_import_declaration(self, ast: &Ast<'_>) -> Option<ImportDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ImportDeclaration) {
            Some(ImportDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_export_named_declaration(self, ast: &Ast<'_>) -> Option<ExportNamedDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ExportNamedDeclaration) {
            Some(ExportNamedDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_export_default_declaration(self, ast: &Ast<'_>) -> Option<ExportDefaultDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ExportDefaultDeclaration) {
            Some(ExportDefaultDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_export_all_declaration(self, ast: &Ast<'_>) -> Option<ExportAllDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ExportAllDeclaration) {
            Some(ExportAllDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_export_assignment(self, ast: &Ast<'_>) -> Option<TsExportAssignment> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsExportAssignment) {
            Some(TsExportAssignment(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_namespace_export_declaration(
        self,
        ast: &Ast<'_>,
    ) -> Option<TsNamespaceExportDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsNamespaceExportDeclaration) {
            Some(TsNamespaceExportDeclaration(self.0))
        } else {
            None
        }
    }
}
impl Decl {
    #[inline]
    pub fn is_variable_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::VariableDeclaration
    }
    #[inline]
    pub fn is_function(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::Function
    }
    #[inline]
    pub fn is_class(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::Class
    }
    #[inline]
    pub fn is_ts_function(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsFunction
    }
    #[inline]
    pub fn is_ts_type_alias_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTypeAliasDeclaration
    }
    #[inline]
    pub fn is_ts_interface_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsInterfaceDeclaration
    }
    #[inline]
    pub fn is_ts_enum_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsEnumDeclaration
    }
    #[inline]
    pub fn is_ts_module_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsModuleDeclaration
    }
    #[inline]
    pub fn is_ts_global_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsGlobalDeclaration
    }
    #[inline]
    pub fn is_ts_import_equals_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsImportEqualsDeclaration
    }
    #[inline]
    pub fn as_variable_declaration(self, ast: &Ast<'_>) -> Option<VariableDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::VariableDeclaration) {
            Some(VariableDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_function(self, ast: &Ast<'_>) -> Option<Function> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::Function) {
            Some(Function(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_class(self, ast: &Ast<'_>) -> Option<Class> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::Class) {
            Some(Class(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_function(self, ast: &Ast<'_>) -> Option<TsFunction> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsFunction) {
            Some(TsFunction(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_type_alias_declaration(self, ast: &Ast<'_>) -> Option<TsTypeAliasDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTypeAliasDeclaration) {
            Some(TsTypeAliasDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_interface_declaration(self, ast: &Ast<'_>) -> Option<TsInterfaceDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsInterfaceDeclaration) {
            Some(TsInterfaceDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_enum_declaration(self, ast: &Ast<'_>) -> Option<TsEnumDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsEnumDeclaration) {
            Some(TsEnumDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_module_declaration(self, ast: &Ast<'_>) -> Option<TsModuleDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsModuleDeclaration) {
            Some(TsModuleDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_global_declaration(self, ast: &Ast<'_>) -> Option<TsGlobalDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsGlobalDeclaration) {
            Some(TsGlobalDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_import_equals_declaration(
        self,
        ast: &Ast<'_>,
    ) -> Option<TsImportEqualsDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsImportEqualsDeclaration) {
            Some(TsImportEqualsDeclaration(self.0))
        } else {
            None
        }
    }
}
impl Expr {
    #[inline]
    pub fn is_identifier_reference(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierReference
    }
    #[inline]
    pub fn is_this_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ThisExpression
    }
    #[inline]
    pub fn is_super(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::Super
    }
    #[inline]
    pub fn is_meta_property(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::MetaProperty
    }
    #[inline]
    pub fn is_string_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::StringLiteral
    }
    #[inline]
    pub fn is_numeric_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::NumericLiteral
    }
    #[inline]
    pub fn is_big_int_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BigIntLiteral
    }
    #[inline]
    pub fn is_boolean_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BooleanLiteral
    }
    #[inline]
    pub fn is_null_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::NullLiteral
    }
    #[inline]
    pub fn is_reg_exp_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::RegExpLiteral
    }
    #[inline]
    pub fn is_template_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TemplateLiteral
    }
    #[inline]
    pub fn is_binary_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BinaryExpression
    }
    #[inline]
    pub fn is_logical_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::LogicalExpression
    }
    #[inline]
    pub fn is_unary_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::UnaryExpression
    }
    #[inline]
    pub fn is_update_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::UpdateExpression
    }
    #[inline]
    pub fn is_assignment_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::AssignmentExpression
    }
    #[inline]
    pub fn is_conditional_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ConditionalExpression
    }
    #[inline]
    pub fn is_sequence_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::SequenceExpression
    }
    #[inline]
    pub fn is_member_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::MemberExpression
    }
    #[inline]
    pub fn is_call_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::CallExpression
    }
    #[inline]
    pub fn is_chain_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ChainExpression
    }
    #[inline]
    pub fn is_new_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::NewExpression
    }
    #[inline]
    pub fn is_tagged_template_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TaggedTemplateExpression
    }
    #[inline]
    pub fn is_arrow_function_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ArrowFunctionExpression
    }
    #[inline]
    pub fn is_array_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ArrayExpression
    }
    #[inline]
    pub fn is_object_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ObjectExpression
    }
    #[inline]
    pub fn is_parenthesized_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ParenthesizedExpression
    }
    #[inline]
    pub fn is_function(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::Function
    }
    #[inline]
    pub fn is_class(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::Class
    }
    #[inline]
    pub fn is_import_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ImportExpression
    }
    #[inline]
    pub fn is_await_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::AwaitExpression
    }
    #[inline]
    pub fn is_yield_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::YieldExpression
    }
    #[inline]
    pub fn is_private_identifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::PrivateIdentifier
    }
    #[inline]
    pub fn is_ts_as_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsAsExpression
    }
    #[inline]
    pub fn is_ts_satisfies_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsSatisfiesExpression
    }
    #[inline]
    pub fn is_ts_type_assertion(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTypeAssertion
    }
    #[inline]
    pub fn is_ts_non_null_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsNonNullExpression
    }
    #[inline]
    pub fn is_ts_instantiation_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsInstantiationExpression
    }
    #[inline]
    pub fn is_jsx_element(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxElement
    }
    #[inline]
    pub fn is_jsx_fragment(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxFragment
    }
    #[inline]
    pub fn as_identifier_reference(self, ast: &Ast<'_>) -> Option<IdentifierReference> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierReference) {
            Some(IdentifierReference(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_this_expression(self, ast: &Ast<'_>) -> Option<ThisExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ThisExpression) {
            Some(ThisExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_super(self, ast: &Ast<'_>) -> Option<Super> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::Super) {
            Some(Super(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_meta_property(self, ast: &Ast<'_>) -> Option<MetaProperty> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::MetaProperty) {
            Some(MetaProperty(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_string_literal(self, ast: &Ast<'_>) -> Option<StringLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::StringLiteral) {
            Some(StringLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_numeric_literal(self, ast: &Ast<'_>) -> Option<NumericLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::NumericLiteral) {
            Some(NumericLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_big_int_literal(self, ast: &Ast<'_>) -> Option<BigIntLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BigIntLiteral) {
            Some(BigIntLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_boolean_literal(self, ast: &Ast<'_>) -> Option<BooleanLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BooleanLiteral) {
            Some(BooleanLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_null_literal(self, ast: &Ast<'_>) -> Option<NullLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::NullLiteral) {
            Some(NullLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_reg_exp_literal(self, ast: &Ast<'_>) -> Option<RegExpLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::RegExpLiteral) {
            Some(RegExpLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_template_literal(self, ast: &Ast<'_>) -> Option<TemplateLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TemplateLiteral) {
            Some(TemplateLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_binary_expression(self, ast: &Ast<'_>) -> Option<BinaryExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BinaryExpression) {
            Some(BinaryExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_logical_expression(self, ast: &Ast<'_>) -> Option<LogicalExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::LogicalExpression) {
            Some(LogicalExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_unary_expression(self, ast: &Ast<'_>) -> Option<UnaryExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::UnaryExpression) {
            Some(UnaryExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_update_expression(self, ast: &Ast<'_>) -> Option<UpdateExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::UpdateExpression) {
            Some(UpdateExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_assignment_expression(self, ast: &Ast<'_>) -> Option<AssignmentExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::AssignmentExpression) {
            Some(AssignmentExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_conditional_expression(self, ast: &Ast<'_>) -> Option<ConditionalExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ConditionalExpression) {
            Some(ConditionalExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_sequence_expression(self, ast: &Ast<'_>) -> Option<SequenceExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::SequenceExpression) {
            Some(SequenceExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_member_expression(self, ast: &Ast<'_>) -> Option<MemberExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::MemberExpression) {
            Some(MemberExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_call_expression(self, ast: &Ast<'_>) -> Option<CallExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::CallExpression) {
            Some(CallExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_chain_expression(self, ast: &Ast<'_>) -> Option<ChainExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ChainExpression) {
            Some(ChainExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_new_expression(self, ast: &Ast<'_>) -> Option<NewExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::NewExpression) {
            Some(NewExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_tagged_template_expression(self, ast: &Ast<'_>) -> Option<TaggedTemplateExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TaggedTemplateExpression) {
            Some(TaggedTemplateExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_arrow_function_expression(self, ast: &Ast<'_>) -> Option<ArrowFunctionExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ArrowFunctionExpression) {
            Some(ArrowFunctionExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_array_expression(self, ast: &Ast<'_>) -> Option<ArrayExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ArrayExpression) {
            Some(ArrayExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_object_expression(self, ast: &Ast<'_>) -> Option<ObjectExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ObjectExpression) {
            Some(ObjectExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_parenthesized_expression(self, ast: &Ast<'_>) -> Option<ParenthesizedExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ParenthesizedExpression) {
            Some(ParenthesizedExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_function(self, ast: &Ast<'_>) -> Option<Function> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::Function) {
            Some(Function(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_class(self, ast: &Ast<'_>) -> Option<Class> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::Class) {
            Some(Class(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_import_expression(self, ast: &Ast<'_>) -> Option<ImportExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ImportExpression) {
            Some(ImportExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_await_expression(self, ast: &Ast<'_>) -> Option<AwaitExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::AwaitExpression) {
            Some(AwaitExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_yield_expression(self, ast: &Ast<'_>) -> Option<YieldExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::YieldExpression) {
            Some(YieldExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_private_identifier(self, ast: &Ast<'_>) -> Option<PrivateIdentifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::PrivateIdentifier) {
            Some(PrivateIdentifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_as_expression(self, ast: &Ast<'_>) -> Option<TsAsExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsAsExpression) {
            Some(TsAsExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_satisfies_expression(self, ast: &Ast<'_>) -> Option<TsSatisfiesExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsSatisfiesExpression) {
            Some(TsSatisfiesExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_type_assertion(self, ast: &Ast<'_>) -> Option<TsTypeAssertion> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTypeAssertion) {
            Some(TsTypeAssertion(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_non_null_expression(self, ast: &Ast<'_>) -> Option<TsNonNullExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsNonNullExpression) {
            Some(TsNonNullExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_instantiation_expression(
        self,
        ast: &Ast<'_>,
    ) -> Option<TsInstantiationExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsInstantiationExpression) {
            Some(TsInstantiationExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_element(self, ast: &Ast<'_>) -> Option<JsxElement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxElement) {
            Some(JsxElement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_fragment(self, ast: &Ast<'_>) -> Option<JsxFragment> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxFragment) {
            Some(JsxFragment(self.0))
        } else {
            None
        }
    }
}
impl BindingPattern {
    #[inline]
    pub fn is_binding_identifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BindingIdentifier
    }
    #[inline]
    pub fn is_simple_assignment_target(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference
                | NodeKind::MemberExpression
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
        )
    }
    #[inline]
    pub fn is_assignment_pattern(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::AssignmentPattern
    }
    #[inline]
    pub fn is_binding_rest_element(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BindingRestElement
    }
    #[inline]
    pub fn is_array_pattern(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ArrayPattern
    }
    #[inline]
    pub fn is_object_pattern(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ObjectPattern
    }
    #[inline]
    pub fn as_binding_identifier(self, ast: &Ast<'_>) -> Option<BindingIdentifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BindingIdentifier) {
            Some(BindingIdentifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_simple_assignment_target(self, ast: &Ast<'_>) -> Option<SimpleAssignmentTarget> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference
                | NodeKind::MemberExpression
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
        ) {
            Some(SimpleAssignmentTarget(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_assignment_pattern(self, ast: &Ast<'_>) -> Option<AssignmentPattern> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::AssignmentPattern) {
            Some(AssignmentPattern(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_binding_rest_element(self, ast: &Ast<'_>) -> Option<BindingRestElement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BindingRestElement) {
            Some(BindingRestElement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_array_pattern(self, ast: &Ast<'_>) -> Option<ArrayPattern> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ArrayPattern) {
            Some(ArrayPattern(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_object_pattern(self, ast: &Ast<'_>) -> Option<ObjectPattern> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ObjectPattern) {
            Some(ObjectPattern(self.0))
        } else {
            None
        }
    }
}
impl AssignmentTarget {
    #[inline]
    pub fn is_simple_assignment_target(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference
                | NodeKind::MemberExpression
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
        )
    }
    #[inline]
    pub fn is_array_assignment_target(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ArrayPattern
    }
    #[inline]
    pub fn is_object_assignment_target(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ObjectPattern
    }
    #[inline]
    pub fn as_simple_assignment_target(self, ast: &Ast<'_>) -> Option<SimpleAssignmentTarget> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference
                | NodeKind::MemberExpression
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
        ) {
            Some(SimpleAssignmentTarget(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_array_assignment_target(self, ast: &Ast<'_>) -> Option<ArrayPattern> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ArrayPattern) {
            Some(ArrayPattern(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_object_assignment_target(self, ast: &Ast<'_>) -> Option<ObjectPattern> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ObjectPattern) {
            Some(ObjectPattern(self.0))
        } else {
            None
        }
    }
}
impl SimpleAssignmentTarget {
    #[inline]
    pub fn is_identifier_reference(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierReference
    }
    #[inline]
    pub fn is_member_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::MemberExpression
    }
    #[inline]
    pub fn is_ts_as_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsAsExpression
    }
    #[inline]
    pub fn is_ts_satisfies_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsSatisfiesExpression
    }
    #[inline]
    pub fn is_ts_type_assertion(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTypeAssertion
    }
    #[inline]
    pub fn is_ts_non_null_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsNonNullExpression
    }
    #[inline]
    pub fn as_identifier_reference(self, ast: &Ast<'_>) -> Option<IdentifierReference> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierReference) {
            Some(IdentifierReference(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_member_expression(self, ast: &Ast<'_>) -> Option<MemberExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::MemberExpression) {
            Some(MemberExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_as_expression(self, ast: &Ast<'_>) -> Option<TsAsExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsAsExpression) {
            Some(TsAsExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_satisfies_expression(self, ast: &Ast<'_>) -> Option<TsSatisfiesExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsSatisfiesExpression) {
            Some(TsSatisfiesExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_type_assertion(self, ast: &Ast<'_>) -> Option<TsTypeAssertion> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTypeAssertion) {
            Some(TsTypeAssertion(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_non_null_expression(self, ast: &Ast<'_>) -> Option<TsNonNullExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsNonNullExpression) {
            Some(TsNonNullExpression(self.0))
        } else {
            None
        }
    }
}
impl PropertyKey {
    #[inline]
    pub fn is_identifier_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierName
    }
    #[inline]
    pub fn is_expr(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        )
    }
    #[inline]
    pub fn as_identifier_name(self, ast: &Ast<'_>) -> Option<IdentifierName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierName) {
            Some(IdentifierName(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_expr(self, ast: &Ast<'_>) -> Option<Expr> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        ) {
            Some(Expr(self.0))
        } else {
            None
        }
    }
}
impl ModuleExportName {
    #[inline]
    pub fn is_identifier_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierName
    }
    #[inline]
    pub fn is_string_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::StringLiteral
    }
    #[inline]
    pub fn as_identifier_name(self, ast: &Ast<'_>) -> Option<IdentifierName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierName) {
            Some(IdentifierName(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_string_literal(self, ast: &Ast<'_>) -> Option<StringLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::StringLiteral) {
            Some(StringLiteral(self.0))
        } else {
            None
        }
    }
}
impl Argument {
    #[inline]
    pub fn is_expr(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        )
    }
    #[inline]
    pub fn is_spread_element(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::SpreadElement
    }
    #[inline]
    pub fn as_expr(self, ast: &Ast<'_>) -> Option<Expr> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        ) {
            Some(Expr(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_spread_element(self, ast: &Ast<'_>) -> Option<SpreadElement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::SpreadElement) {
            Some(SpreadElement(self.0))
        } else {
            None
        }
    }
}
impl ObjectPropertyKind {
    #[inline]
    pub fn is_object_property(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ObjectProperty
    }
    #[inline]
    pub fn is_spread_element(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::SpreadElement
    }
    #[inline]
    pub fn as_object_property(self, ast: &Ast<'_>) -> Option<ObjectProperty> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ObjectProperty) {
            Some(ObjectProperty(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_spread_element(self, ast: &Ast<'_>) -> Option<SpreadElement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::SpreadElement) {
            Some(SpreadElement(self.0))
        } else {
            None
        }
    }
}
impl ForStatementInit {
    #[inline]
    pub fn is_variable_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::VariableDeclaration
    }
    #[inline]
    pub fn is_expr(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        )
    }
    #[inline]
    pub fn as_variable_declaration(self, ast: &Ast<'_>) -> Option<VariableDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::VariableDeclaration) {
            Some(VariableDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_expr(self, ast: &Ast<'_>) -> Option<Expr> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        ) {
            Some(Expr(self.0))
        } else {
            None
        }
    }
}
impl ForStatementLeft {
    #[inline]
    pub fn is_variable_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::VariableDeclaration
    }
    #[inline]
    pub fn is_assignment_target(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference
                | NodeKind::MemberExpression
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::ArrayPattern
                | NodeKind::ObjectPattern
        )
    }
    #[inline]
    pub fn as_variable_declaration(self, ast: &Ast<'_>) -> Option<VariableDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::VariableDeclaration) {
            Some(VariableDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_assignment_target(self, ast: &Ast<'_>) -> Option<AssignmentTarget> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference
                | NodeKind::MemberExpression
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::ArrayPattern
                | NodeKind::ObjectPattern
        ) {
            Some(AssignmentTarget(self.0))
        } else {
            None
        }
    }
}
impl ArrowFunctionBody {
    #[inline]
    pub fn is_function_body(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::FunctionBody
    }
    #[inline]
    pub fn is_expr(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        )
    }
    #[inline]
    pub fn as_function_body(self, ast: &Ast<'_>) -> Option<FunctionBody> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::FunctionBody) {
            Some(FunctionBody(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_expr(self, ast: &Ast<'_>) -> Option<Expr> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        ) {
            Some(Expr(self.0))
        } else {
            None
        }
    }
}
impl FormalParameterItem {
    #[inline]
    pub fn is_formal_parameter(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::FormalParameter
    }
    #[inline]
    pub fn is_ts_parameter_property(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsParameterProperty
    }
    #[inline]
    pub fn as_formal_parameter(self, ast: &Ast<'_>) -> Option<FormalParameter> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::FormalParameter) {
            Some(FormalParameter(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_parameter_property(self, ast: &Ast<'_>) -> Option<TsParameterProperty> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsParameterProperty) {
            Some(TsParameterProperty(self.0))
        } else {
            None
        }
    }
}
impl FormalParameterPattern {
    #[inline]
    pub fn is_binding_identifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BindingIdentifier
    }
    #[inline]
    pub fn is_array_pattern(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ArrayPattern
    }
    #[inline]
    pub fn is_object_pattern(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ObjectPattern
    }
    #[inline]
    pub fn as_binding_identifier(self, ast: &Ast<'_>) -> Option<BindingIdentifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BindingIdentifier) {
            Some(BindingIdentifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_array_pattern(self, ast: &Ast<'_>) -> Option<ArrayPattern> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ArrayPattern) {
            Some(ArrayPattern(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_object_pattern(self, ast: &Ast<'_>) -> Option<ObjectPattern> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ObjectPattern) {
            Some(ObjectPattern(self.0))
        } else {
            None
        }
    }
}
impl ClassElement {
    #[inline]
    pub fn is_method_definition(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::MethodDefinition
    }
    #[inline]
    pub fn is_property_definition(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::PropertyDefinition
    }
    #[inline]
    pub fn is_static_block(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::StaticBlock
    }
    #[inline]
    pub fn is_ts_method_definition(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsMethodDefinition
    }
    #[inline]
    pub fn is_ts_index_signature(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsIndexSignature
    }
    #[inline]
    pub fn as_method_definition(self, ast: &Ast<'_>) -> Option<MethodDefinition> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::MethodDefinition) {
            Some(MethodDefinition(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_property_definition(self, ast: &Ast<'_>) -> Option<PropertyDefinition> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::PropertyDefinition) {
            Some(PropertyDefinition(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_static_block(self, ast: &Ast<'_>) -> Option<StaticBlock> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::StaticBlock) {
            Some(StaticBlock(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_method_definition(self, ast: &Ast<'_>) -> Option<TsMethodDefinition> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsMethodDefinition) {
            Some(TsMethodDefinition(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_index_signature(self, ast: &Ast<'_>) -> Option<TsIndexSignature> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsIndexSignature) {
            Some(TsIndexSignature(self.0))
        } else {
            None
        }
    }
}
impl ImportDeclarationSpecifier {
    #[inline]
    pub fn is_import_specifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ImportSpecifier
    }
    #[inline]
    pub fn is_import_default_specifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ImportDefaultSpecifier
    }
    #[inline]
    pub fn is_import_namespace_specifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ImportNamespaceSpecifier
    }
    #[inline]
    pub fn as_import_specifier(self, ast: &Ast<'_>) -> Option<ImportSpecifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ImportSpecifier) {
            Some(ImportSpecifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_import_default_specifier(self, ast: &Ast<'_>) -> Option<ImportDefaultSpecifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ImportDefaultSpecifier) {
            Some(ImportDefaultSpecifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_import_namespace_specifier(self, ast: &Ast<'_>) -> Option<ImportNamespaceSpecifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ImportNamespaceSpecifier) {
            Some(ImportNamespaceSpecifier(self.0))
        } else {
            None
        }
    }
}
impl ExportDefaultDeclarationKind {
    #[inline]
    pub fn is_expr(self, ast: &Ast<'_>) -> bool {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        match kind {
            NodeKind::IdentifierReference => true,
            NodeKind::ThisExpression => true,
            NodeKind::Super => true,
            NodeKind::MetaProperty => true,
            NodeKind::StringLiteral => true,
            NodeKind::NumericLiteral => true,
            NodeKind::BigIntLiteral => true,
            NodeKind::BooleanLiteral => true,
            NodeKind::NullLiteral => true,
            NodeKind::RegExpLiteral => true,
            NodeKind::TemplateLiteral => true,
            NodeKind::BinaryExpression => true,
            NodeKind::LogicalExpression => true,
            NodeKind::UnaryExpression => true,
            NodeKind::UpdateExpression => true,
            NodeKind::AssignmentExpression => true,
            NodeKind::ConditionalExpression => true,
            NodeKind::SequenceExpression => true,
            NodeKind::MemberExpression => true,
            NodeKind::CallExpression => true,
            NodeKind::ChainExpression => true,
            NodeKind::NewExpression => true,
            NodeKind::TaggedTemplateExpression => true,
            NodeKind::ArrowFunctionExpression => true,
            NodeKind::ArrayExpression => true,
            NodeKind::ObjectExpression => true,
            NodeKind::ParenthesizedExpression => true,
            NodeKind::ImportExpression => true,
            NodeKind::AwaitExpression => true,
            NodeKind::YieldExpression => true,
            NodeKind::PrivateIdentifier => true,
            NodeKind::TsAsExpression => true,
            NodeKind::TsSatisfiesExpression => true,
            NodeKind::TsTypeAssertion => true,
            NodeKind::TsNonNullExpression => true,
            NodeKind::TsInstantiationExpression => true,
            NodeKind::JsxElement => true,
            NodeKind::JsxFragment => true,
            NodeKind::Function => {
                let function = Function(self.0);
                function.function_type(ast) != FunctionType::FunctionDeclaration
            }
            NodeKind::Class => {
                let class = Class(self.0);
                class.class_type(ast) != ClassType::ClassDeclaration
            }
            _ => false,
        }
    }
    #[inline]
    pub fn is_function(self, ast: &Ast<'_>) -> bool {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if kind == NodeKind::Function {
            let function = Function(self.0);
            function.function_type(ast) == FunctionType::FunctionDeclaration
        } else {
            false
        }
    }
    #[inline]
    pub fn is_class(self, ast: &Ast<'_>) -> bool {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if kind == NodeKind::Class {
            let class = Class(self.0);
            class.class_type(ast) == ClassType::ClassDeclaration
        } else {
            false
        }
    }
    #[inline]
    pub fn is_ts_function(self, ast: &Ast<'_>) -> bool {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        matches!(kind, NodeKind::TsFunction)
    }
    #[inline]
    pub fn is_ts_interface_declaration(self, ast: &Ast<'_>) -> bool {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        matches!(kind, NodeKind::TsInterfaceDeclaration)
    }
    #[inline]
    pub fn as_expr(self, ast: &Ast<'_>) -> Option<Expr> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if match kind {
            NodeKind::IdentifierReference => true,
            NodeKind::ThisExpression => true,
            NodeKind::Super => true,
            NodeKind::MetaProperty => true,
            NodeKind::StringLiteral => true,
            NodeKind::NumericLiteral => true,
            NodeKind::BigIntLiteral => true,
            NodeKind::BooleanLiteral => true,
            NodeKind::NullLiteral => true,
            NodeKind::RegExpLiteral => true,
            NodeKind::TemplateLiteral => true,
            NodeKind::BinaryExpression => true,
            NodeKind::LogicalExpression => true,
            NodeKind::UnaryExpression => true,
            NodeKind::UpdateExpression => true,
            NodeKind::AssignmentExpression => true,
            NodeKind::ConditionalExpression => true,
            NodeKind::SequenceExpression => true,
            NodeKind::MemberExpression => true,
            NodeKind::CallExpression => true,
            NodeKind::ChainExpression => true,
            NodeKind::NewExpression => true,
            NodeKind::TaggedTemplateExpression => true,
            NodeKind::ArrowFunctionExpression => true,
            NodeKind::ArrayExpression => true,
            NodeKind::ObjectExpression => true,
            NodeKind::ParenthesizedExpression => true,
            NodeKind::ImportExpression => true,
            NodeKind::AwaitExpression => true,
            NodeKind::YieldExpression => true,
            NodeKind::PrivateIdentifier => true,
            NodeKind::TsAsExpression => true,
            NodeKind::TsSatisfiesExpression => true,
            NodeKind::TsTypeAssertion => true,
            NodeKind::TsNonNullExpression => true,
            NodeKind::TsInstantiationExpression => true,
            NodeKind::JsxElement => true,
            NodeKind::JsxFragment => true,
            NodeKind::Function => {
                let function = Function(self.0);
                function.function_type(ast) != FunctionType::FunctionDeclaration
            }
            NodeKind::Class => {
                let class = Class(self.0);
                class.class_type(ast) != ClassType::ClassDeclaration
            }
            _ => false,
        } {
            Some(Expr(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_function(self, ast: &Ast<'_>) -> Option<Function> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if if kind == NodeKind::Function {
            let function = Function(self.0);
            function.function_type(ast) == FunctionType::FunctionDeclaration
        } else {
            false
        } {
            Some(Function(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_class(self, ast: &Ast<'_>) -> Option<Class> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if if kind == NodeKind::Class {
            let class = Class(self.0);
            class.class_type(ast) == ClassType::ClassDeclaration
        } else {
            false
        } {
            Some(Class(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_function(self, ast: &Ast<'_>) -> Option<TsFunction> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsFunction) {
            Some(TsFunction(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_interface_declaration(self, ast: &Ast<'_>) -> Option<TsInterfaceDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsInterfaceDeclaration) {
            Some(TsInterfaceDeclaration(self.0))
        } else {
            None
        }
    }
}
impl TsType {
    #[inline]
    pub fn is_ts_any_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsAnyKeyword
    }
    #[inline]
    pub fn is_ts_unknown_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsUnknownKeyword
    }
    #[inline]
    pub fn is_ts_never_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsNeverKeyword
    }
    #[inline]
    pub fn is_ts_void_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsVoidKeyword
    }
    #[inline]
    pub fn is_ts_null_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsNullKeyword
    }
    #[inline]
    pub fn is_ts_undefined_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsUndefinedKeyword
    }
    #[inline]
    pub fn is_ts_string_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsStringKeyword
    }
    #[inline]
    pub fn is_ts_number_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsNumberKeyword
    }
    #[inline]
    pub fn is_ts_big_int_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsBigIntKeyword
    }
    #[inline]
    pub fn is_ts_boolean_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsBooleanKeyword
    }
    #[inline]
    pub fn is_ts_symbol_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsSymbolKeyword
    }
    #[inline]
    pub fn is_ts_object_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsObjectKeyword
    }
    #[inline]
    pub fn is_ts_intrinsic_keyword(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsIntrinsicKeyword
    }
    #[inline]
    pub fn is_ts_this_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsThisType
    }
    #[inline]
    pub fn is_ts_type_reference(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTypeReference
    }
    #[inline]
    pub fn is_ts_type_query(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTypeQuery
    }
    #[inline]
    pub fn is_ts_import_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsImportType
    }
    #[inline]
    pub fn is_ts_literal_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsLiteralType
    }
    #[inline]
    pub fn is_ts_template_literal_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTemplateLiteralType
    }
    #[inline]
    pub fn is_ts_array_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsArrayType
    }
    #[inline]
    pub fn is_ts_indexed_access_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsIndexedAccessType
    }
    #[inline]
    pub fn is_ts_tuple_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTupleType
    }
    #[inline]
    pub fn is_ts_optional_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsOptionalType
    }
    #[inline]
    pub fn is_ts_rest_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsRestType
    }
    #[inline]
    pub fn is_ts_js_doc_nullable_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsJsDocNullableType
    }
    #[inline]
    pub fn is_ts_js_doc_non_nullable_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsJsDocNonNullableType
    }
    #[inline]
    pub fn is_ts_js_doc_unknown_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsJsDocUnknownType
    }
    #[inline]
    pub fn is_ts_union_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsUnionType
    }
    #[inline]
    pub fn is_ts_intersection_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsIntersectionType
    }
    #[inline]
    pub fn is_ts_conditional_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsConditionalType
    }
    #[inline]
    pub fn is_ts_infer_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsInferType
    }
    #[inline]
    pub fn is_ts_type_operator(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTypeOperator
    }
    #[inline]
    pub fn is_ts_parenthesized_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsParenthesizedType
    }
    #[inline]
    pub fn is_ts_function_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsFunctionType
    }
    #[inline]
    pub fn is_ts_constructor_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsConstructorType
    }
    #[inline]
    pub fn is_ts_type_predicate(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTypePredicate
    }
    #[inline]
    pub fn is_ts_type_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsTypeLiteral
    }
    #[inline]
    pub fn is_ts_mapped_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsMappedType
    }
    #[inline]
    pub fn as_ts_any_keyword(self, ast: &Ast<'_>) -> Option<TsAnyKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsAnyKeyword) {
            Some(TsAnyKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_unknown_keyword(self, ast: &Ast<'_>) -> Option<TsUnknownKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsUnknownKeyword) {
            Some(TsUnknownKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_never_keyword(self, ast: &Ast<'_>) -> Option<TsNeverKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsNeverKeyword) {
            Some(TsNeverKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_void_keyword(self, ast: &Ast<'_>) -> Option<TsVoidKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsVoidKeyword) {
            Some(TsVoidKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_null_keyword(self, ast: &Ast<'_>) -> Option<TsNullKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsNullKeyword) {
            Some(TsNullKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_undefined_keyword(self, ast: &Ast<'_>) -> Option<TsUndefinedKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsUndefinedKeyword) {
            Some(TsUndefinedKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_string_keyword(self, ast: &Ast<'_>) -> Option<TsStringKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsStringKeyword) {
            Some(TsStringKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_number_keyword(self, ast: &Ast<'_>) -> Option<TsNumberKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsNumberKeyword) {
            Some(TsNumberKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_big_int_keyword(self, ast: &Ast<'_>) -> Option<TsBigIntKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsBigIntKeyword) {
            Some(TsBigIntKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_boolean_keyword(self, ast: &Ast<'_>) -> Option<TsBooleanKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsBooleanKeyword) {
            Some(TsBooleanKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_symbol_keyword(self, ast: &Ast<'_>) -> Option<TsSymbolKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsSymbolKeyword) {
            Some(TsSymbolKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_object_keyword(self, ast: &Ast<'_>) -> Option<TsObjectKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsObjectKeyword) {
            Some(TsObjectKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_intrinsic_keyword(self, ast: &Ast<'_>) -> Option<TsIntrinsicKeyword> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsIntrinsicKeyword) {
            Some(TsIntrinsicKeyword(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_this_type(self, ast: &Ast<'_>) -> Option<TsThisType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsThisType) {
            Some(TsThisType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_type_reference(self, ast: &Ast<'_>) -> Option<TsTypeReference> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTypeReference) {
            Some(TsTypeReference(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_type_query(self, ast: &Ast<'_>) -> Option<TsTypeQuery> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTypeQuery) {
            Some(TsTypeQuery(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_import_type(self, ast: &Ast<'_>) -> Option<TsImportType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsImportType) {
            Some(TsImportType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_literal_type(self, ast: &Ast<'_>) -> Option<TsLiteralType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsLiteralType) {
            Some(TsLiteralType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_template_literal_type(self, ast: &Ast<'_>) -> Option<TsTemplateLiteralType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTemplateLiteralType) {
            Some(TsTemplateLiteralType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_array_type(self, ast: &Ast<'_>) -> Option<TsArrayType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsArrayType) {
            Some(TsArrayType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_indexed_access_type(self, ast: &Ast<'_>) -> Option<TsIndexedAccessType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsIndexedAccessType) {
            Some(TsIndexedAccessType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_tuple_type(self, ast: &Ast<'_>) -> Option<TsTupleType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTupleType) {
            Some(TsTupleType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_optional_type(self, ast: &Ast<'_>) -> Option<TsOptionalType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsOptionalType) {
            Some(TsOptionalType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_rest_type(self, ast: &Ast<'_>) -> Option<TsRestType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsRestType) {
            Some(TsRestType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_js_doc_nullable_type(self, ast: &Ast<'_>) -> Option<TsJsDocNullableType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsJsDocNullableType) {
            Some(TsJsDocNullableType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_js_doc_non_nullable_type(self, ast: &Ast<'_>) -> Option<TsJsDocNonNullableType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsJsDocNonNullableType) {
            Some(TsJsDocNonNullableType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_js_doc_unknown_type(self, ast: &Ast<'_>) -> Option<TsJsDocUnknownType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsJsDocUnknownType) {
            Some(TsJsDocUnknownType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_union_type(self, ast: &Ast<'_>) -> Option<TsUnionType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsUnionType) {
            Some(TsUnionType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_intersection_type(self, ast: &Ast<'_>) -> Option<TsIntersectionType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsIntersectionType) {
            Some(TsIntersectionType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_conditional_type(self, ast: &Ast<'_>) -> Option<TsConditionalType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsConditionalType) {
            Some(TsConditionalType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_infer_type(self, ast: &Ast<'_>) -> Option<TsInferType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsInferType) {
            Some(TsInferType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_type_operator(self, ast: &Ast<'_>) -> Option<TsTypeOperator> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTypeOperator) {
            Some(TsTypeOperator(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_parenthesized_type(self, ast: &Ast<'_>) -> Option<TsParenthesizedType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsParenthesizedType) {
            Some(TsParenthesizedType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_function_type(self, ast: &Ast<'_>) -> Option<TsFunctionType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsFunctionType) {
            Some(TsFunctionType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_constructor_type(self, ast: &Ast<'_>) -> Option<TsConstructorType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsConstructorType) {
            Some(TsConstructorType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_type_predicate(self, ast: &Ast<'_>) -> Option<TsTypePredicate> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTypePredicate) {
            Some(TsTypePredicate(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_type_literal(self, ast: &Ast<'_>) -> Option<TsTypeLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsTypeLiteral) {
            Some(TsTypeLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_mapped_type(self, ast: &Ast<'_>) -> Option<TsMappedType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsMappedType) {
            Some(TsMappedType(self.0))
        } else {
            None
        }
    }
}
impl TsTypeName {
    #[inline]
    pub fn is_identifier_reference(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierReference
    }
    #[inline]
    pub fn is_ts_qualified_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsQualifiedName
    }
    #[inline]
    pub fn as_identifier_reference(self, ast: &Ast<'_>) -> Option<IdentifierReference> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierReference) {
            Some(IdentifierReference(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_qualified_name(self, ast: &Ast<'_>) -> Option<TsQualifiedName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsQualifiedName) {
            Some(TsQualifiedName(self.0))
        } else {
            None
        }
    }
}
impl TsQualifiedNameLeft {
    #[inline]
    pub fn is_identifier_reference(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierReference
    }
    #[inline]
    pub fn is_identifier_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierName
    }
    #[inline]
    pub fn is_binding_identifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BindingIdentifier
    }
    #[inline]
    pub fn is_this_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ThisExpression
    }
    #[inline]
    pub fn is_ts_qualified_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsQualifiedName
    }
    #[inline]
    pub fn as_identifier_reference(self, ast: &Ast<'_>) -> Option<IdentifierReference> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierReference) {
            Some(IdentifierReference(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_identifier_name(self, ast: &Ast<'_>) -> Option<IdentifierName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierName) {
            Some(IdentifierName(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_binding_identifier(self, ast: &Ast<'_>) -> Option<BindingIdentifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BindingIdentifier) {
            Some(BindingIdentifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_this_expression(self, ast: &Ast<'_>) -> Option<ThisExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ThisExpression) {
            Some(ThisExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_qualified_name(self, ast: &Ast<'_>) -> Option<TsQualifiedName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsQualifiedName) {
            Some(TsQualifiedName(self.0))
        } else {
            None
        }
    }
}
impl TsImportTypeQualifier {
    #[inline]
    pub fn is_identifier_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierName
    }
    #[inline]
    pub fn is_ts_qualified_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsQualifiedName
    }
    #[inline]
    pub fn as_identifier_name(self, ast: &Ast<'_>) -> Option<IdentifierName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierName) {
            Some(IdentifierName(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_qualified_name(self, ast: &Ast<'_>) -> Option<TsQualifiedName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsQualifiedName) {
            Some(TsQualifiedName(self.0))
        } else {
            None
        }
    }
}
impl TsTypeQueryExprName {
    #[inline]
    pub fn is_ts_type_name(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference | NodeKind::TsQualifiedName
        )
    }
    #[inline]
    pub fn is_this_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::ThisExpression
    }
    #[inline]
    pub fn is_ts_import_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsImportType
    }
    #[inline]
    pub fn as_ts_type_name(self, ast: &Ast<'_>) -> Option<TsTypeName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference | NodeKind::TsQualifiedName
        ) {
            Some(TsTypeName(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_this_expression(self, ast: &Ast<'_>) -> Option<ThisExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::ThisExpression) {
            Some(ThisExpression(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_import_type(self, ast: &Ast<'_>) -> Option<TsImportType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsImportType) {
            Some(TsImportType(self.0))
        } else {
            None
        }
    }
}
impl TsLiteral {
    #[inline]
    pub fn is_string_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::StringLiteral
    }
    #[inline]
    pub fn is_numeric_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::NumericLiteral
    }
    #[inline]
    pub fn is_big_int_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BigIntLiteral
    }
    #[inline]
    pub fn is_boolean_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BooleanLiteral
    }
    #[inline]
    pub fn is_template_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TemplateLiteral
    }
    #[inline]
    pub fn is_unary_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::UnaryExpression
    }
    #[inline]
    pub fn as_string_literal(self, ast: &Ast<'_>) -> Option<StringLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::StringLiteral) {
            Some(StringLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_numeric_literal(self, ast: &Ast<'_>) -> Option<NumericLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::NumericLiteral) {
            Some(NumericLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_big_int_literal(self, ast: &Ast<'_>) -> Option<BigIntLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BigIntLiteral) {
            Some(BigIntLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_boolean_literal(self, ast: &Ast<'_>) -> Option<BooleanLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BooleanLiteral) {
            Some(BooleanLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_template_literal(self, ast: &Ast<'_>) -> Option<TemplateLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TemplateLiteral) {
            Some(TemplateLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_unary_expression(self, ast: &Ast<'_>) -> Option<UnaryExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::UnaryExpression) {
            Some(UnaryExpression(self.0))
        } else {
            None
        }
    }
}
impl TsTupleElement {
    #[inline]
    pub fn is_ts_type(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::TsAnyKeyword
                | NodeKind::TsUnknownKeyword
                | NodeKind::TsNeverKeyword
                | NodeKind::TsVoidKeyword
                | NodeKind::TsNullKeyword
                | NodeKind::TsUndefinedKeyword
                | NodeKind::TsStringKeyword
                | NodeKind::TsNumberKeyword
                | NodeKind::TsBigIntKeyword
                | NodeKind::TsBooleanKeyword
                | NodeKind::TsSymbolKeyword
                | NodeKind::TsObjectKeyword
                | NodeKind::TsIntrinsicKeyword
                | NodeKind::TsThisType
                | NodeKind::TsTypeReference
                | NodeKind::TsTypeQuery
                | NodeKind::TsImportType
                | NodeKind::TsLiteralType
                | NodeKind::TsTemplateLiteralType
                | NodeKind::TsArrayType
                | NodeKind::TsIndexedAccessType
                | NodeKind::TsTupleType
                | NodeKind::TsOptionalType
                | NodeKind::TsRestType
                | NodeKind::TsJsDocNullableType
                | NodeKind::TsJsDocNonNullableType
                | NodeKind::TsJsDocUnknownType
                | NodeKind::TsUnionType
                | NodeKind::TsIntersectionType
                | NodeKind::TsConditionalType
                | NodeKind::TsInferType
                | NodeKind::TsTypeOperator
                | NodeKind::TsParenthesizedType
                | NodeKind::TsFunctionType
                | NodeKind::TsConstructorType
                | NodeKind::TsTypePredicate
                | NodeKind::TsTypeLiteral
                | NodeKind::TsMappedType
        )
    }
    #[inline]
    pub fn is_ts_named_tuple_member(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsNamedTupleMember
    }
    #[inline]
    pub fn as_ts_type(self, ast: &Ast<'_>) -> Option<TsType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::TsAnyKeyword
                | NodeKind::TsUnknownKeyword
                | NodeKind::TsNeverKeyword
                | NodeKind::TsVoidKeyword
                | NodeKind::TsNullKeyword
                | NodeKind::TsUndefinedKeyword
                | NodeKind::TsStringKeyword
                | NodeKind::TsNumberKeyword
                | NodeKind::TsBigIntKeyword
                | NodeKind::TsBooleanKeyword
                | NodeKind::TsSymbolKeyword
                | NodeKind::TsObjectKeyword
                | NodeKind::TsIntrinsicKeyword
                | NodeKind::TsThisType
                | NodeKind::TsTypeReference
                | NodeKind::TsTypeQuery
                | NodeKind::TsImportType
                | NodeKind::TsLiteralType
                | NodeKind::TsTemplateLiteralType
                | NodeKind::TsArrayType
                | NodeKind::TsIndexedAccessType
                | NodeKind::TsTupleType
                | NodeKind::TsOptionalType
                | NodeKind::TsRestType
                | NodeKind::TsJsDocNullableType
                | NodeKind::TsJsDocNonNullableType
                | NodeKind::TsJsDocUnknownType
                | NodeKind::TsUnionType
                | NodeKind::TsIntersectionType
                | NodeKind::TsConditionalType
                | NodeKind::TsInferType
                | NodeKind::TsTypeOperator
                | NodeKind::TsParenthesizedType
                | NodeKind::TsFunctionType
                | NodeKind::TsConstructorType
                | NodeKind::TsTypePredicate
                | NodeKind::TsTypeLiteral
                | NodeKind::TsMappedType
        ) {
            Some(TsType(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_named_tuple_member(self, ast: &Ast<'_>) -> Option<TsNamedTupleMember> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsNamedTupleMember) {
            Some(TsNamedTupleMember(self.0))
        } else {
            None
        }
    }
}
impl TsTypeElement {
    #[inline]
    pub fn is_ts_property_signature(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsPropertySignature
    }
    #[inline]
    pub fn is_ts_method_signature(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsMethodSignature
    }
    #[inline]
    pub fn is_ts_call_signature_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsCallSignatureDeclaration
    }
    #[inline]
    pub fn is_ts_construct_signature_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsConstructSignatureDeclaration
    }
    #[inline]
    pub fn is_ts_index_signature(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsIndexSignature
    }
    #[inline]
    pub fn as_ts_property_signature(self, ast: &Ast<'_>) -> Option<TsPropertySignature> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsPropertySignature) {
            Some(TsPropertySignature(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_method_signature(self, ast: &Ast<'_>) -> Option<TsMethodSignature> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsMethodSignature) {
            Some(TsMethodSignature(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_call_signature_declaration(
        self,
        ast: &Ast<'_>,
    ) -> Option<TsCallSignatureDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsCallSignatureDeclaration) {
            Some(TsCallSignatureDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_construct_signature_declaration(
        self,
        ast: &Ast<'_>,
    ) -> Option<TsConstructSignatureDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsConstructSignatureDeclaration) {
            Some(TsConstructSignatureDeclaration(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_index_signature(self, ast: &Ast<'_>) -> Option<TsIndexSignature> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsIndexSignature) {
            Some(TsIndexSignature(self.0))
        } else {
            None
        }
    }
}
impl TsTypePredicateName {
    #[inline]
    pub fn is_identifier_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierName
    }
    #[inline]
    pub fn is_ts_this_type(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsThisType
    }
    #[inline]
    pub fn as_identifier_name(self, ast: &Ast<'_>) -> Option<IdentifierName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierName) {
            Some(IdentifierName(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_this_type(self, ast: &Ast<'_>) -> Option<TsThisType> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsThisType) {
            Some(TsThisType(self.0))
        } else {
            None
        }
    }
}
impl TsEnumMemberName {
    #[inline]
    pub fn is_identifier_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::IdentifierName
    }
    #[inline]
    pub fn is_string_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::StringLiteral
    }
    #[inline]
    pub fn is_template_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TemplateLiteral
    }
    #[inline]
    pub fn as_identifier_name(self, ast: &Ast<'_>) -> Option<IdentifierName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::IdentifierName) {
            Some(IdentifierName(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_string_literal(self, ast: &Ast<'_>) -> Option<StringLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::StringLiteral) {
            Some(StringLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_template_literal(self, ast: &Ast<'_>) -> Option<TemplateLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TemplateLiteral) {
            Some(TemplateLiteral(self.0))
        } else {
            None
        }
    }
}
impl TsModuleName {
    #[inline]
    pub fn is_binding_identifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::BindingIdentifier
    }
    #[inline]
    pub fn is_string_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::StringLiteral
    }
    #[inline]
    pub fn is_ts_qualified_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsQualifiedName
    }
    #[inline]
    pub fn as_binding_identifier(self, ast: &Ast<'_>) -> Option<BindingIdentifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::BindingIdentifier) {
            Some(BindingIdentifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_string_literal(self, ast: &Ast<'_>) -> Option<StringLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::StringLiteral) {
            Some(StringLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_qualified_name(self, ast: &Ast<'_>) -> Option<TsQualifiedName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsQualifiedName) {
            Some(TsQualifiedName(self.0))
        } else {
            None
        }
    }
}
impl TsModuleBody {
    #[inline]
    pub fn is_ts_module_block(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsModuleBlock
    }
    #[inline]
    pub fn is_ts_module_declaration(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsModuleDeclaration
    }
    #[inline]
    pub fn as_ts_module_block(self, ast: &Ast<'_>) -> Option<TsModuleBlock> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsModuleBlock) {
            Some(TsModuleBlock(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_module_declaration(self, ast: &Ast<'_>) -> Option<TsModuleDeclaration> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsModuleDeclaration) {
            Some(TsModuleDeclaration(self.0))
        } else {
            None
        }
    }
}
impl TsModuleReference {
    #[inline]
    pub fn is_ts_type_name(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference | NodeKind::TsQualifiedName
        )
    }
    #[inline]
    pub fn is_ts_external_module_reference(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::TsExternalModuleReference
    }
    #[inline]
    pub fn as_ts_type_name(self, ast: &Ast<'_>) -> Option<TsTypeName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference | NodeKind::TsQualifiedName
        ) {
            Some(TsTypeName(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_ts_external_module_reference(
        self,
        ast: &Ast<'_>,
    ) -> Option<TsExternalModuleReference> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::TsExternalModuleReference) {
            Some(TsExternalModuleReference(self.0))
        } else {
            None
        }
    }
}
impl JsxElementName {
    #[inline]
    pub fn is_jsx_identifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxIdentifier
    }
    #[inline]
    pub fn is_jsx_namespaced_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxNamespacedName
    }
    #[inline]
    pub fn is_jsx_member_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxMemberExpression
    }
    #[inline]
    pub fn as_jsx_identifier(self, ast: &Ast<'_>) -> Option<JsxIdentifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxIdentifier) {
            Some(JsxIdentifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_namespaced_name(self, ast: &Ast<'_>) -> Option<JsxNamespacedName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxNamespacedName) {
            Some(JsxNamespacedName(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_member_expression(self, ast: &Ast<'_>) -> Option<JsxMemberExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxMemberExpression) {
            Some(JsxMemberExpression(self.0))
        } else {
            None
        }
    }
}
impl JsxMemberExpressionObject {
    #[inline]
    pub fn is_jsx_identifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxIdentifier
    }
    #[inline]
    pub fn is_jsx_member_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxMemberExpression
    }
    #[inline]
    pub fn as_jsx_identifier(self, ast: &Ast<'_>) -> Option<JsxIdentifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxIdentifier) {
            Some(JsxIdentifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_member_expression(self, ast: &Ast<'_>) -> Option<JsxMemberExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxMemberExpression) {
            Some(JsxMemberExpression(self.0))
        } else {
            None
        }
    }
}
impl JsxAttributeName {
    #[inline]
    pub fn is_jsx_identifier(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxIdentifier
    }
    #[inline]
    pub fn is_jsx_namespaced_name(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxNamespacedName
    }
    #[inline]
    pub fn as_jsx_identifier(self, ast: &Ast<'_>) -> Option<JsxIdentifier> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxIdentifier) {
            Some(JsxIdentifier(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_namespaced_name(self, ast: &Ast<'_>) -> Option<JsxNamespacedName> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxNamespacedName) {
            Some(JsxNamespacedName(self.0))
        } else {
            None
        }
    }
}
impl JsxAttributeItem {
    #[inline]
    pub fn is_jsx_attribute(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxAttribute
    }
    #[inline]
    pub fn is_jsx_spread_attribute(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxSpreadAttribute
    }
    #[inline]
    pub fn as_jsx_attribute(self, ast: &Ast<'_>) -> Option<JsxAttribute> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxAttribute) {
            Some(JsxAttribute(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_spread_attribute(self, ast: &Ast<'_>) -> Option<JsxSpreadAttribute> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxSpreadAttribute) {
            Some(JsxSpreadAttribute(self.0))
        } else {
            None
        }
    }
}
impl JsxAttributeValue {
    #[inline]
    pub fn is_string_literal(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::StringLiteral
    }
    #[inline]
    pub fn is_jsx_expression_container(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxExpressionContainer
    }
    #[inline]
    pub fn is_jsx_element(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxElement
    }
    #[inline]
    pub fn is_jsx_fragment(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxFragment
    }
    #[inline]
    pub fn as_string_literal(self, ast: &Ast<'_>) -> Option<StringLiteral> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::StringLiteral) {
            Some(StringLiteral(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_expression_container(self, ast: &Ast<'_>) -> Option<JsxExpressionContainer> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxExpressionContainer) {
            Some(JsxExpressionContainer(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_element(self, ast: &Ast<'_>) -> Option<JsxElement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxElement) {
            Some(JsxElement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_fragment(self, ast: &Ast<'_>) -> Option<JsxFragment> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxFragment) {
            Some(JsxFragment(self.0))
        } else {
            None
        }
    }
}
impl JsxExpression {
    #[inline]
    pub fn is_expr(self, ast: &Ast<'_>) -> bool {
        matches!(
            ast.node_kind(self.0),
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        )
    }
    #[inline]
    pub fn is_jsx_empty_expression(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxEmptyExpression
    }
    #[inline]
    pub fn as_expr(self, ast: &Ast<'_>) -> Option<Expr> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(
            kind,
            NodeKind::IdentifierReference
                | NodeKind::ThisExpression
                | NodeKind::Super
                | NodeKind::MetaProperty
                | NodeKind::StringLiteral
                | NodeKind::NumericLiteral
                | NodeKind::BigIntLiteral
                | NodeKind::BooleanLiteral
                | NodeKind::NullLiteral
                | NodeKind::RegExpLiteral
                | NodeKind::TemplateLiteral
                | NodeKind::BinaryExpression
                | NodeKind::LogicalExpression
                | NodeKind::UnaryExpression
                | NodeKind::UpdateExpression
                | NodeKind::AssignmentExpression
                | NodeKind::ConditionalExpression
                | NodeKind::SequenceExpression
                | NodeKind::MemberExpression
                | NodeKind::CallExpression
                | NodeKind::ChainExpression
                | NodeKind::NewExpression
                | NodeKind::TaggedTemplateExpression
                | NodeKind::ArrowFunctionExpression
                | NodeKind::ArrayExpression
                | NodeKind::ObjectExpression
                | NodeKind::ParenthesizedExpression
                | NodeKind::Function
                | NodeKind::Class
                | NodeKind::ImportExpression
                | NodeKind::AwaitExpression
                | NodeKind::YieldExpression
                | NodeKind::PrivateIdentifier
                | NodeKind::TsAsExpression
                | NodeKind::TsSatisfiesExpression
                | NodeKind::TsTypeAssertion
                | NodeKind::TsNonNullExpression
                | NodeKind::TsInstantiationExpression
                | NodeKind::JsxElement
                | NodeKind::JsxFragment
        ) {
            Some(Expr(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_empty_expression(self, ast: &Ast<'_>) -> Option<JsxEmptyExpression> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxEmptyExpression) {
            Some(JsxEmptyExpression(self.0))
        } else {
            None
        }
    }
}
impl JsxChild {
    #[inline]
    pub fn is_jsx_text(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxText
    }
    #[inline]
    pub fn is_jsx_expression_container(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxExpressionContainer
    }
    #[inline]
    pub fn is_jsx_spread_child(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxSpreadChild
    }
    #[inline]
    pub fn is_jsx_element(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxElement
    }
    #[inline]
    pub fn is_jsx_fragment(self, ast: &Ast<'_>) -> bool {
        ast.node_kind(self.0) == NodeKind::JsxFragment
    }
    #[inline]
    pub fn as_jsx_text(self, ast: &Ast<'_>) -> Option<JsxText> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxText) {
            Some(JsxText(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_expression_container(self, ast: &Ast<'_>) -> Option<JsxExpressionContainer> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxExpressionContainer) {
            Some(JsxExpressionContainer(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_spread_child(self, ast: &Ast<'_>) -> Option<JsxSpreadChild> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxSpreadChild) {
            Some(JsxSpreadChild(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_element(self, ast: &Ast<'_>) -> Option<JsxElement> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxElement) {
            Some(JsxElement(self.0))
        } else {
            None
        }
    }
    #[inline]
    pub fn as_jsx_fragment(self, ast: &Ast<'_>) -> Option<JsxFragment> {
        let kind = unsafe { ast.node_kind_unchecked(self.0) };
        if matches!(kind, NodeKind::JsxFragment) {
            Some(JsxFragment(self.0))
        } else {
            None
        }
    }
}
