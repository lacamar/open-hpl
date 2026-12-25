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

#include "resources/Resources.h"

#include "resources/LowLevelResources.h"
#include "resources/FileSearcher.h"
#include "resources/ImageManager.h"
#include "resources/GpuShaderManager.h"
#include "resources/ParticleManager.h"
#include "resources/SoundManager.h"
#include "resources/FontManager.h"
#include "resources/ScriptManager.h"
#include "resources/TextureManager.h"
#include "resources/MaterialManager.h"
#include "resources/MeshManager.h"
#include "resources/MeshLoaderHandler.h"
#include "resources/SoundEntityManager.h"
#include "resources/AnimationManager.h"
#include "resources/VideoManager.h"
#include "resources/EntFileManager.h"
#include "resources/ConfigFile.h"
#include "resources/LanguageFile.h"
#include "resources/XmlDocument.h"
#include "resources/BitmapLoaderHandler.h"
#include "resources/WorldLoaderHandler.h"
#include "resources/VideoLoaderHandler.h"
#include "resources/BinaryBuffer.h"

#include "resources/WorldLoaderHplMap.h"
#include "resources/WorldLoaderHpm.h"

#include "system/System.h"
#include "system/LowLevelSystem.h"
#include "system/String.h"
#include "system/Platform.h"

#include "resources/RustResMgr.h"

namespace hpl {

	//////////////////////////////////////////////////////////////////////////
	// CONSTRUCTORS
	//////////////////////////////////////////////////////////////////////////

	//-----------------------------------------------------------------------

	bool cResources::mbForceCacheLoadingAndSkipSaving = false;
	tWString cResources::msMeshCacheDir = _W("");
	bool cResources::mbCreateAndLoadCompressedMaps= false; 

	//-----------------------------------------------------------------------

	cResources::cResources(iLowLevelResources *apLowLevelResources,iLowLevelGraphics *apLowLevelGraphics)
		: iUpdateable("Resources"), mpRs(NULL), mpInit(NULL)
	{
		static_assert(offsetof(cResources, mpRs) == 40 && offsetof(cResources, mpInit) == 48 && offsetof(cResources, mpLowLevelResources) == 56 && offsetof(cResources, mpLowLevelGraphics) == 64, "rust/src/resources/h4_ops.rs");
		static_assert(offsetof(cResources, mpLowLevelSystem) == 72 && offsetof(cResources, mpFileSearcher) == 80 && offsetof(cResources, mpImageManager) == 88 && offsetof(cResources, mpGpuShaderManager) == 96, "rust/src/resources/h4_ops.rs");
		static_assert(offsetof(cResources, mpParticleManager) == 104 && offsetof(cResources, mpSoundManager) == 112 && offsetof(cResources, mpFontManager) == 120 && offsetof(cResources, mpScriptManager) == 128, "rust/src/resources/h4_ops.rs");
		static_assert(offsetof(cResources, mpTextureManager) == 136 && offsetof(cResources, mpMaterialManager) == 144 && offsetof(cResources, mpSoundEntityManager) == 152 && offsetof(cResources, mpAnimationManager) == 160, "rust/src/resources/h4_ops.rs");
		static_assert(offsetof(cResources, mpVideoManager) == 168 && offsetof(cResources, mpEntFileManager) == 176 && offsetof(cResources, mpLanguageFile) == 184 && offsetof(cResources, mpMeshManager) == 192, "rust/src/resources/h4_ops.rs");
		static_assert(offsetof(cResources, mpMeshLoaderHandler) == 200 && offsetof(cResources, mpBitmapLoaderHandler) == 208 && offsetof(cResources, mpWorldLoaderHandler) == 216 && offsetof(cResources, mpVideoLoaderHandler) == 224, "rust/src/resources/h4_ops.rs");
		mpLowLevelResources = apLowLevelResources;
		mpLowLevelGraphics = apLowLevelGraphics;

		mpFileSearcher = hplNew( cFileSearcher, () );

		mpLanguageFile = NULL;
		H4Setup();
	}

	cResources::~cResources()
	{
		Destroy();
	}

	//-----------------------------------------------------------------------
	
	static_assert(sizeof(cMeshLoaderHandler) == 80 && sizeof(cBitmapLoaderHandler) == 80 && sizeof(cWorldLoaderHandler) == 96 && sizeof(cVideoLoaderHandler) == 80, "rust/src/resources/h4_ops.rs");
	static_assert(sizeof(cImageManager) == 288 && sizeof(cGpuShaderManager) == 248 && sizeof(cParticleManager) == 152 && sizeof(cSoundManager) == 176, "rust/src/resources/h4_ops.rs");
	static_assert(sizeof(cFontManager) == 160 && sizeof(cScriptManager) == 152 && sizeof(cTextureManager) == 216 && sizeof(cMaterialManager) == 208, "rust/src/resources/h4_ops.rs");
	static_assert(sizeof(cMeshManager) == 192 && sizeof(cSoundEntityManager) == 168 && sizeof(cAnimationManager) == 152 && sizeof(cVideoManager) == 152, "rust/src/resources/h4_ops.rs");
	static_assert(sizeof(cEntFileManager) == 144 && sizeof(cWorldLoaderHplMap) == 304 && sizeof(cWorldLoaderHpm) == 48 && sizeof(cBinaryBuffer) == 40, "rust/src/resources/h4_ops.rs");
	static_assert(sizeof(cResourceVarsObject) == 40 && sizeof(tString) == 32, "rust/src/resources/vars.rs VARS_OFFSET, SCRATCH_OFFSET, CxxStr");

	//////////////////////////////////////////////////////////////////////////
	// PUBLIC METHODS
	//////////////////////////////////////////////////////////////////////////
	
	//-----------------------------------------------------------------------

	/**
	 * \todo File searcher should check so if the dir is allready added and if so return false and not add
	 * \param &asDir 
	 * \param &asMask 
	 * \return 
	 */
	bool cResources::AddResourceDir(const tWString &asDir, bool abAddSubDirectories, const tString &asMask)
	{
		return ohpl_h4_res_add_dir(mpRs, reinterpret_cast<const uint32_t*>(asDir.data()), asDir.size(), abAddSubDirectories, RM_STR(asMask));
	}

	void cResources::ClearResourceDirs()
	{	
		ohpl_h4_res_clear_dirs(mpRs);
	}

	//-----------------------------------------------------------------------

	bool cResources::AddLanguageFile(const tString &asFilePath, bool abAddResourceDirs, const tWString &asAltPath)
	{
		if(mpLanguageFile == NULL)
		{
			mpLanguageFile = hplNew( cLanguageFile, (this) );
		}

		return mpLanguageFile->AddFromFile(cString::To16Char(asFilePath), abAddResourceDirs, asAltPath);
	}

	void cResources::ClearTranslations()
	{
		if(mpLanguageFile)
		{
			hplDelete(mpLanguageFile);
			mpLanguageFile = NULL;
		}
	}

	const tWString& cResources::Translate(const tString& asCat, const tString& asName)
	{
		if(mpLanguageFile)
		{
			return mpLanguageFile->Translate(asCat,asName);
		}
		else
		{
			return mwsEmptyString;
		}
	}

	//-----------------------------------------------------------------------

	void cResources::AddEntityLoader(iEntityLoader* apLoader, bool abSetAsDefault)
	{
		ohpl_h4_res_add_loader(mpRs, false, RM_STR(apLoader->GetName()), apLoader, abSetAsDefault);
	}

	iEntityLoader* cResources::GetEntityLoader(const tString& asName)
	{
		return static_cast<iEntityLoader*>(ohpl_h4_res_get_loader(mpRs, false, RM_STR(asName)));
	}

	//-----------------------------------------------------------------------

	void cResources::AddAreaLoader(iAreaLoader* apLoader, bool abSetAsDefault)
	{
		ohpl_h4_res_add_loader(mpRs, true, RM_STR(apLoader->GetName()), apLoader, abSetAsDefault);
	}

	iAreaLoader* cResources::GetAreaLoader(const tString& asName)
	{
		return static_cast<iAreaLoader*>(ohpl_h4_res_get_loader(mpRs, true, RM_STR(asName)));
	}

	//-----------------------------------------------------------------------

	bool cResources::LoadResourceDirsFile(const tString &asFile, const tWString &asAltPath)
	{
		return ohpl_h4_res_dirs_file(mpRs, RM_STR(asFile), reinterpret_cast<const uint32_t*>(asAltPath.data()), asAltPath.size());
	}
}
