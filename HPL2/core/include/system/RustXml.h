#ifndef HPL_RUST_XML_H
#define HPL_RUST_XML_H

// C ABI of rust/src/xml/ffi.rs.

#include <cstddef>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

struct OhplXmlDoc;

namespace hpl { class cXmlElement; }

extern "C" {
	OhplXmlDoc* ohpl_xml_doc_new();
	void ohpl_xml_doc_free(OhplXmlDoc* doc);
	bool ohpl_xml_doc_load(OhplXmlDoc* doc, const char* data, size_t len, bool readOk);
	void ohpl_xml_doc_error_info(const OhplXmlDoc* doc, int* row, int* col, void (*sink)(void*, const char*, size_t), void* ctx);
	unsigned ohpl_xml_doc_build(OhplXmlDoc* doc, const hpl::cXmlElement* root, void (*visit)(void*, unsigned, hpl::cXmlElement*), void* ctx);
	void ohpl_xml_doc_print_file(const OhplXmlDoc* doc, void (*sink)(void*, const char*, size_t), void* ctx);
	void ohpl_xml_lang_decode(const char* s, size_t n, void (*sink)(void*, const int*, size_t), void* ctx);
}

inline void OhplXmlAssign(void* ctx, const char* p, size_t n) { static_cast<std::string*>(ctx)->assign(p, n); }

struct OhplXmlDocPtr
{
	OhplXmlDoc* p = ohpl_xml_doc_new();
	OhplXmlDocPtr() = default;
	OhplXmlDocPtr(const OhplXmlDocPtr&) = delete;
	OhplXmlDocPtr& operator=(const OhplXmlDocPtr&) = delete;
	~OhplXmlDocPtr() { ohpl_xml_doc_free(p); }
};

// whole-file load: the whole file, size taken from the file position
inline bool OhplXmlLoadFile(OhplXmlDoc* doc, FILE* file)
{
	fseek(file, 0, SEEK_END);
	long length = ftell(file);
	fseek(file, 0, SEEK_SET);
	if (length <= 0)
		return ohpl_xml_doc_load(doc, nullptr, 0, true);
	std::vector<char> buf(length);
	bool ok = fread(buf.data(), length, 1, file) == 1;
	return ohpl_xml_doc_load(doc, buf.data(), length, ok);
}


#endif
