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

#ifndef HPL_RESOURCE_LOADER_HANDLER_H
#define HPL_RESOURCE_LOADER_HANDLER_H

#include <cstddef>

#include "system/SystemTypes.h"
#include "resources/ResourceLoader.h"
#include "resources/RustResources.h"
#include "resources/RustResourcesH4.h"

namespace hpl {

	//------------------------------------

	class iResourceLoaderHandler
	{
	public:
		iResourceLoaderHandler();
		virtual ~iResourceLoaderHandler()
		{
			static_assert(offsetof(iResourceLoaderHandler, mHOps) == 8 && offsetof(iResourceLoaderHandler, mvSupportedTypes) == 32 && offsetof(iResourceLoaderHandler, mpLoaders) == 56, "rust/src/resources/handler_cxx.rs");
			static_assert(offsetof(iResourceLoader, mpExtensions) == 8, "rust/src/resources/handler_cxx.rs");
			DeleteLoaders();
		}
		iResourceLoaderHandler(const iResourceLoaderHandler&) = delete;
		iResourceLoaderHandler& operator=(const iResourceLoaderHandler&) = delete;

		void AddLoader(iResourceLoader *apLoader);

		tStringVec* GetSupportedTypes(){ return &mvSupportedTypes;}

	protected:
		virtual void SetupLoader(iResourceLoader *apLoader)=0;
		virtual void* H4Call(int alWhat, void *apLoader, const OhplH3WStr &aFile, int64_t alArg, void *apArg){ return NULL; }
		virtual void AddSupportedType(const char *apExt, size_t alLen){ mvSupportedTypes.push_back(tString(apExt, alLen)); }
		static tWString H4Wide(const OhplH3WStr &aStr){ return tWString(reinterpret_cast<const wchar_t*>(aStr.p), aStr.n); }
		OhplH4HandlerOps mHOps;

		tStringVec mvSupportedTypes;

		OhplLoaderTable *mpLoaders;

	private:
		void DeleteLoaders();
	};

};
#endif // HPL_RESOURCE_LOADER_HANDLER_H
