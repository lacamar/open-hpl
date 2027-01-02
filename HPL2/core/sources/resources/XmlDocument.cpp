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

	cXmlDocumentTiny::~cXmlDocumentTiny() = default;

	//-----------------------------------------------------------------------
}
