/* Private borrowed-snapshot boundary around the pinned libmandoc structures. */
#ifndef MANT_MANDOC_SHIM_H
#define MANT_MANDOC_SHIM_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

struct mant_mandoc_document;
struct mant_mandoc_node;
struct mant_mandoc_table_cell;
struct mant_mandoc_table_layout_cell;
struct mant_mandoc_eqn_box;
struct mparse;

/* Private controlled-omission hook and result, not a CVS error-number ABI. */
void mant_mandoc_note_escape_depth_limit(void);
int mant_mandoc_document_escape_depth_truncated(const struct mant_mandoc_document *);

struct mant_mandoc_source {
	const char		*path;
	const unsigned char	*data;
	size_t			 length;
};

struct mant_mandoc_resolved_source {
	const char		*path;
	const unsigned char	*data;
	size_t			 length;
};

/* Borrowed scalar/string projection of one live libmandoc syntax node. */
struct mant_mandoc_node_view {
	int			 kind;
	int			 section;
	int			 end_kind;
	const struct mant_mandoc_node *end_body;
	int			 reference_quotes_title;
	const char		*macro_name;
	const char		*text;
	const char		*tag;
	int			 line;
	int			 column;
	size_t			 flow_epoch;
	unsigned int		 inline_invocation;
	int			 table_escape;
	int			 table_source_recovery_safe;
	int			 table_row_kind;
	int			 table_alignment;
	int			 table_column_count;
	unsigned char		 table_decimal_point;
	unsigned char		 table_width_edges;
	int			 table_frame;
	int			 table_allbox;
	int			 table_left_border;
	const struct mant_mandoc_table_layout_cell *table_layout_cells;
	unsigned int		 flags;
	int			 list_kind;
	int			 definition_list_style;
	int			 display_kind;
	int			 font_kind;
	int			 author_mode;
	int			 compact;
	const char		*offset;
	const char		*width;
	const char *const	*cols;
	size_t			 ncols;
	const char		*enclosure_open;
	const char		*enclosure_close;
	const struct mant_mandoc_eqn_box *equation;
	const struct mant_mandoc_table_cell *table_cells;
	const struct mant_mandoc_table_cell *table_rule_data;
	const struct mant_mandoc_table_rule_cell *table_rule_cells;
	const struct mant_mandoc_node *child;
	const struct mant_mandoc_node *next;
};

/* Borrowed, one-box eqn(7) facts. Child/sibling pointers remain parser-owned. */
struct mant_mandoc_eqn_box_view {
	int			 kind;
	int			 font;
	int			 position;
	int			 size;
	size_t			 expected_args;
	size_t			 actual_args;
	const char		*text;
	int			 text_role;
	int			 gnu_ldots;
	const char		*left;
	const char		*right;
	const char		*top;
	const char		*bottom;
	const struct mant_mandoc_eqn_box *first;
	const struct mant_mandoc_eqn_box *next;
};

/* Borrowed projection of one live tbl(7) data cell. */
struct mant_mandoc_table_cell_view {
	unsigned int		 column;
	const char		*text;
	int			 kind;
	int			 text_block;
	int			 source_recovery_safe;
	int			 vertical_continuation;
	unsigned int		 column_span;
	unsigned int		 row_span;
	int			 alignment;
	int			 font;
	const struct mant_mandoc_table_cell *next;
};

/* Shared layout slots, traversed once for each declaration identity. */
struct mant_mandoc_table_layout_cell_view {
	unsigned int		 column;
	int			 kind;
	size_t			 minimum_width;
	size_t			 spacing;
	unsigned int		 width_flags;
	int			 right_border;
	const struct mant_mandoc_table_layout_cell *next;
};

/* Borrowed owned-AST inputs for out.c::tblcalc, never native pointers. */
struct mant_mandoc_table_measure_cell {
	unsigned int column;
	int kind;
	size_t minimum_width;
	size_t spacing;
	unsigned int width_flags;
	const char *text;
	unsigned int following_spans;
	int text_block;
};
typedef size_t (*mant_mandoc_measure_text)(const char *, void *);
int mant_mandoc_table_measure(const struct mant_mandoc_table_measure_cell *,
    size_t, unsigned int, unsigned char, unsigned int, size_t, size_t,
    mant_mandoc_measure_text, void *, size_t *, size_t *, size_t *);
size_t mant_mandoc_table_number_padding(const char *, unsigned char, size_t,
    size_t, mant_mandoc_measure_text, void *);
int mant_mandoc_table_hline_input(const char *);
int mant_mandoc_table_hmotion_input(const char *, int);
size_t mant_mandoc_table_hmotion_columns(const char *);
int mant_mandoc_table_motion_argument(const char *, int *, size_t *);
size_t mant_mandoc_table_line_length(size_t, size_t, const char *);
size_t mant_mandoc_table_measure_cell_size(void);
size_t mant_mandoc_table_measure_cell_align(void);
const size_t *mant_mandoc_table_measure_cell_offsets(size_t *);

/* Borrowed projection of one layout-only tbl(7) rule cell. */
struct mant_mandoc_table_rule_cell_view {
	int			 kind;
	const struct mant_mandoc_table_rule_cell *next;
};

typedef int (*mant_mandoc_source_resolver)(void *, const char *,
    const char *, struct mant_mandoc_resolved_source *);

enum mant_mandoc_macroset {
	MANT_MANDOC_MACROSET_NONE = 0,
	MANT_MANDOC_MACROSET_MDOC = 1,
	MANT_MANDOC_MACROSET_MAN = 2
};

enum mant_mandoc_node_kind {
	MANT_MANDOC_ROOT = 0,
	MANT_MANDOC_BLOCK = 1,
	MANT_MANDOC_HEAD = 2,
	MANT_MANDOC_BODY = 3,
	MANT_MANDOC_TAIL = 4,
	MANT_MANDOC_ELEMENT = 5,
	MANT_MANDOC_TEXT = 6,
	MANT_MANDOC_COMMENT = 7,
	MANT_MANDOC_TABLE = 8,
	MANT_MANDOC_EQUATION = 9
};

enum mant_mandoc_table_row_kind {
	MANT_MANDOC_TABLE_ROW_NONE = 0,
	MANT_MANDOC_TABLE_ROW_DATA = 1,
	MANT_MANDOC_TABLE_ROW_HORIZ = 2,
	MANT_MANDOC_TABLE_ROW_DHORIZ = 3,
	MANT_MANDOC_TABLE_ROW_LAYOUT_RULE = 4
};

enum mant_mandoc_list_kind {
	MANT_MANDOC_LIST_NONE = 0,
	MANT_MANDOC_LIST_BULLET = 1,
	MANT_MANDOC_LIST_ORDERED = 2,
	MANT_MANDOC_LIST_DEFINITION = 3,
	MANT_MANDOC_LIST_COLUMN = 4,
	MANT_MANDOC_LIST_PLAIN = 5,
	MANT_MANDOC_LIST_DASH = 6
};

enum mant_mandoc_definition_list_style {
	MANT_MANDOC_DEFINITION_LIST_NONE = 0,
	MANT_MANDOC_DEFINITION_LIST_TAG = 1,
	MANT_MANDOC_DEFINITION_LIST_DIAG = 2,
	MANT_MANDOC_DEFINITION_LIST_HANG = 3,
	MANT_MANDOC_DEFINITION_LIST_INSET = 4,
	MANT_MANDOC_DEFINITION_LIST_OHANG = 5
};

enum mant_mandoc_display_kind {
	MANT_MANDOC_DISPLAY_NONE = 0,
	MANT_MANDOC_DISPLAY_LITERAL = 1,
	MANT_MANDOC_DISPLAY_FILLED = 2,
	MANT_MANDOC_DISPLAY_UNFILLED = 3,
	MANT_MANDOC_DISPLAY_CENTERED = 4
};

enum mant_mandoc_font_kind {
	MANT_MANDOC_FONT_NONE = 0,
	MANT_MANDOC_FONT_EMPHASIS = 1,
	MANT_MANDOC_FONT_LITERAL = 2,
	MANT_MANDOC_FONT_SYMBOLIC = 3
};

enum mant_mandoc_author_mode {
	MANT_MANDOC_AUTHOR_NONE = 0,
	MANT_MANDOC_AUTHOR_SPLIT = 1,
	MANT_MANDOC_AUTHOR_NOSPLIT = 2
};

#define MANT_MANDOC_NODE_GENERATED (1U << 0)
#define MANT_MANDOC_NODE_SENTENCE_END (1U << 1)
#define MANT_MANDOC_NODE_NO_PRINT (1U << 2)
#define MANT_MANDOC_NODE_NO_FILL (1U << 3)
#define MANT_MANDOC_NODE_DEEP_LINK_TARGET (1U << 4)
#define MANT_MANDOC_NODE_PERMALINK (1U << 5)
#define MANT_MANDOC_NODE_LINE_START (1U << 6)
#define MANT_MANDOC_NODE_DELIMITER_OPEN (1U << 7)
#define MANT_MANDOC_NODE_DELIMITER_CLOSE (1U << 8)
#define MANT_MANDOC_NODE_SYNOPSIS_PRETTY (1U << 9)
#define MANT_MANDOC_NODE_TABLE_START (1U << 10)
#define MANT_MANDOC_NODE_BROKEN (1U << 11)
#define MANT_MANDOC_NODE_EQUATION_INLINE (1U << 12)
#define MANT_MANDOC_NODE_IP_INCREMENT (1U << 13)
#define MANT_MANDOC_NODE_AUTHORED_TAG (1U << 14)
#define MANT_MANDOC_NODE_TABLE_LEADING_SPACE (1U << 15)

struct mant_mandoc_document *mant_mandoc_parse_file(
    const char *, const char *, int, int, const char *);
struct mant_mandoc_document *mant_mandoc_parse_buffer(
    const char *, const unsigned char *, size_t, const char *, int, int,
    const char *, mant_mandoc_source_resolver, void *);
struct mant_mandoc_document *mant_mandoc_parse_bundle(
    const char *, const struct mant_mandoc_source *, size_t, int,
    const char *);
#ifdef MANT_MANDOC_RENDER
struct mant_mandoc_document *mant_mandoc_render_file(
    const char *, const char *, int, int, const char *, int, size_t, int,
    size_t);
struct mant_mandoc_document *mant_mandoc_render_buffer(
    const char *, const unsigned char *, size_t, const char *, int, int,
    const char *, int, size_t, int, size_t, mant_mandoc_source_resolver,
    void *);
struct mant_mandoc_document *mant_mandoc_render_bundle(
    const char *, const struct mant_mandoc_source *, size_t, int,
    const char *, int, size_t, int, size_t);
#endif
void mant_mandoc_document_free(struct mant_mandoc_document *);

/* Called by the patched memory parser for one active bundle or root resolver. */
int mant_mandoc_read_bundle(struct mparse *, const char *);

/* Internal target of the parser-only open() compile redirect. */
int mant_mandoc_source_open(const char *, int, ...);

int mant_mandoc_document_ok(const struct mant_mandoc_document *);
const char *mant_mandoc_document_error(const struct mant_mandoc_document *);

/* Owned by the document. Source and message are raw display bytes. */
struct mant_mandoc_diagnostic_view {
	const unsigned char	*source;
	size_t			 source_length;
	const unsigned char	*message;
	size_t			 message_length;
	unsigned int		 kind;
	unsigned int		 level;
	unsigned int		 line;
	unsigned int		 column;
};
size_t mant_mandoc_document_diagnostic_count(const struct mant_mandoc_document *);
int mant_mandoc_document_diagnostic(const struct mant_mandoc_document *,
    size_t, struct mant_mandoc_diagnostic_view *);
size_t mant_mandoc_diagnostic_view_size(void);
size_t mant_mandoc_diagnostic_view_align(void);
const size_t *mant_mandoc_diagnostic_view_offsets(size_t *);

int mant_mandoc_document_macroset(const struct mant_mandoc_document *);
const char *mant_mandoc_document_title(const struct mant_mandoc_document *);
const char *mant_mandoc_document_section(const struct mant_mandoc_document *);
const char *mant_mandoc_document_volume(const struct mant_mandoc_document *);
const char *mant_mandoc_document_os(const struct mant_mandoc_document *);
const char *mant_mandoc_document_arch(const struct mant_mandoc_document *);
const char *mant_mandoc_document_name(const struct mant_mandoc_document *);
const char *mant_mandoc_document_date(const struct mant_mandoc_document *);
const char *mant_mandoc_document_alias_target(const struct mant_mandoc_document *);
int mant_mandoc_document_has_body(const struct mant_mandoc_document *);
int mant_mandoc_is_native_roff_request(const char *, size_t);
size_t mant_mandoc_node_view_size(void);
size_t mant_mandoc_node_view_align(void);
const size_t *mant_mandoc_node_view_offsets(size_t *);
size_t mant_mandoc_table_layout_cell_view_size(void);
size_t mant_mandoc_table_layout_cell_view_align(void);
const size_t *mant_mandoc_table_layout_cell_view_offsets(size_t *);
int mant_mandoc_table_layout_cell_snapshot(const struct mant_mandoc_document *,
    const struct mant_mandoc_table_layout_cell *,
    struct mant_mandoc_table_layout_cell_view *);
size_t mant_mandoc_table_cell_view_size(void);
size_t mant_mandoc_table_cell_view_align(void);
const size_t *mant_mandoc_table_cell_view_offsets(size_t *);
size_t mant_mandoc_table_rule_cell_view_size(void);
size_t mant_mandoc_table_rule_cell_view_align(void);
const size_t *mant_mandoc_table_rule_cell_view_offsets(size_t *);
size_t mant_mandoc_eqn_box_view_size(void);
size_t mant_mandoc_eqn_box_view_align(void);
const size_t *mant_mandoc_eqn_box_view_offsets(size_t *);
const struct mant_mandoc_node *mant_mandoc_document_root(
    const struct mant_mandoc_document *);
int mant_mandoc_node_snapshot(struct mant_mandoc_document *,
    const struct mant_mandoc_node *, struct mant_mandoc_node_view *);
int mant_mandoc_table_cell_snapshot(const struct mant_mandoc_document *,
    const struct mant_mandoc_table_cell *,
    struct mant_mandoc_table_cell_view *);
int mant_mandoc_table_rule_cell_snapshot(const struct mant_mandoc_document *,
    const struct mant_mandoc_table_rule_cell *,
    struct mant_mandoc_table_rule_cell_view *);
int mant_mandoc_eqn_box_snapshot(const struct mant_mandoc_document *,
    const struct mant_mandoc_eqn_box *, struct mant_mandoc_eqn_box_view *);
#ifdef MANT_MANDOC_RENDER
const unsigned char *mant_mandoc_document_output(
    const struct mant_mandoc_document *);
size_t mant_mandoc_document_output_length(
    const struct mant_mandoc_document *);
int mant_mandoc_document_render_status(
    const struct mant_mandoc_document *);
#endif

#ifdef __cplusplus
}
#endif

#endif
