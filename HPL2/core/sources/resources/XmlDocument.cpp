/*
 * Copyright © 2009-2020 Frictional Games
 * 
 * This file is part of Amnesia: The Dark Descent.
 * 
 * Amnesia: The Dark Descent is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version. 

 * Amnesia: The Dark Descent is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with Amnesia: The Dark Descent.  If not, see <https://www.gnu.org/licenses/>.
 */

#include "resources/XmlDocument.h"

#include "system/LowLevelSystem.h"
#include "system/String.h"
#include "system/Platform.h"
#include "system/RustXml.h"
#include "impl/XmlDocumentTiny.h"

namespace hpl {

	iXmlNode::iXmlNode(eXmlNodeType aType, iXmlNode *apParent, const tString& asValue)
	{
		static_assert(offsetof(iXmlNode, mType) == 8 && offsetof(iXmlNode, msValue) == 16 && offsetof(iXmlNode, mlstChildren) == 56, "rust/src/resources/xml_tree.rs");
		mType = aType;
		msValue = asValue;
		mpParent = apParent;
	}

	iXmlNode::~iXmlNode()
	{
		DestroyChildren();
	}

	cXmlElement * iXmlNode::CreateChildElement(const tString& asName)
	{
		cXmlElement *pElement = hplNew(cXmlElement, (asName,this));

		AddChild(pElement);

		return pElement;
	}

	cXmlNodeListIterator iXmlNode::GetChildIterator()
	{
		return cXmlNodeListIterator(&mlstChildren);
	}

	cXmlElement::cXmlElement(const tString& asName, iXmlNode* apParent) : iXmlNode(eXmlNodeType_Element,apParent,asName)
	{
		static_assert(offsetof(cXmlElement, m_mapAttributes) == 80 && sizeof(tAttributeMap) == 48, "rust/src/resources/xml_tree.rs");
	}

	cXmlElement::~cXmlElement()
	{
	}

	iXmlDocument::iXmlDocument(const tString& asName) : cXmlElement(asName, NULL), mlErrorRow(0), mlErrorCol(0)
	{
		static_assert(offsetof(iXmlDocument, msFile) == 128 && offsetof(iXmlDocument, msErrorDesc) == 160 && offsetof(iXmlDocument, mlErrorRow) == 192 && offsetof(iXmlDocument, mlErrorCol) == 196, "rust/src/resources/xml_tree.rs");
		msFile = _W("");
	}

	iXmlDocument::~iXmlDocument()
	{
	}

	bool cXmlDocumentTiny::LoadDataFromRust(OhplXmlDoc *apDoc, bool abLoaded)
	{
		if(abLoaded == false)
		{
			int lRow, lCol;
			tString sDesc;
			ohpl_xml_doc_error_info(apDoc, &lRow, &lCol, OhplXmlAssign, &sDesc);
			SaveErrorInfo(sDesc, lRow, lCol);
			return false;
		}
		if(ohpl_xml_doc_load_tree(apDoc, this) == false)
		{
			SaveErrorInfo("No root element", 0, 0);
			return false;
		}
		return true;
	}

	void cXmlDocumentTiny::SaveToString(tString *apDestData)
	{
		OhplXmlDocPtr doc;
		ohpl_xml_doc_build(doc.p, this, NULL, NULL);
		ohpl_xml_doc_print_stream(doc.p, OhplXmlAssign, apDestData);
		OhplXmlDumpBytes("string", apDestData->data(), apDestData->size());
	}

	bool cXmlDocumentTiny::CreateFromString(const tString& asData)
	{
		OhplXmlDocPtr doc;
		bool bOk = ohpl_xml_doc_parse(doc.p, asData.c_str());
		return LoadDataFromRust(doc.p, bOk);
	}

	bool cXmlDocumentTiny::LoadDataFromFile(const tWString& asPath)
	{
		FILE *pFile = cPlatform::OpenFile(asPath, _W("rb"));
		OhplXmlDocPtr doc;
		bool bOk = false;
		if(pFile)
		{
			bOk = OhplXmlLoadFile(doc.p, pFile);
			fclose(pFile);
		}
		return LoadDataFromRust(doc.p, bOk);
	}

	bool cXmlDocumentTiny::SaveDataToFile(const tWString& asPath)
	{
		OhplXmlDocPtr doc;
		ohpl_xml_doc_build(doc.p, this, NULL, NULL);
		if(asPath == _W("")) return false;
		tWString sTmp = asPath + _W(".tmp");
		FILE *pFile = cPlatform::OpenFile(sTmp, _W("w+"));
		if(!pFile) return false;
		bool bRet = OhplXmlSaveFile(doc.p, pFile);
		bRet = fclose(pFile) == 0 && bRet;
		tString sTmp8 = cString::To8Char(sTmp);
		if(bRet && rename(sTmp8.c_str(), cString::To8Char(asPath).c_str()) == 0) return true;
		remove(sTmp8.c_str());
		return false;
	}

	//-----------------------------------------------------------------------
}
